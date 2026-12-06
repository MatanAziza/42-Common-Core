use crate::client_manager::ClientManager;
use crate::client_session::ClientSession;
use crate::error::ServerError;
use game::room::Room;
// use game::game_world::GameWorld;
use protocol::command::{Command, MessageScope};
use protocol::event::{
    Event, EventScope, create_data_chat, create_data_group, create_data_room, create_players_data,
};
use protocol::{error::CommandError, success::Success};
use serde_json::to_string;
use std::sync::{Arc, Mutex};

struct GameWorld {
    players: Vec<String>,
}

impl GameWorld {
    pub fn new() -> GameWorld {
        let mut v = Vec::new();
        v.push("Mat".to_string());
        GameWorld { players: v }
    }
}

pub struct CommandDispatcher {
    clients: Arc<ClientManager>,
    world: Mutex<GameWorld>,
}

enum Response {
    Success(Success),
    CommandError(CommandError),
}

impl CommandDispatcher {
    pub fn new(clients: Arc<ClientManager>) -> Self {
        CommandDispatcher {
            clients,
            world: Mutex::new(GameWorld::new()),
        }
    }

    pub fn dispatch_command(
        &self,
        command: Command,
        client: Arc<ClientSession>,
    ) -> Result<(), ServerError> {
        match command {
            Command::Chat { .. } => self.manage_chat_command(&command, &client)?,
            _ => self.manage_other_command(&command, &client)?,
        }

        Ok(())
    }

    fn manage_chat_command(
        &self,
        command: &Command,
        client: &ClientSession,
    ) -> Result<(), ServerError> {
        let player_name = client.get_player_name();
        // let room = client.get_player_room();
        let room = "grenier".to_string();

        if let Command::Chat { scope, message } = command {
            let event =
                CommandDispatcher::event_from_chat_command(scope, message, &player_name, &room);

            self.send_event(&event, client)?;

            let success_chat = Success::Chat {
                id_player: client.get_player_id(),
            };

            self.send_success(&success_chat, client)?;
        }

        Ok(())
    }

    fn match_command(&self,
        command: &Command) -> Response {
        let result: Success = match command {
            Command::Take{..} => Success::Take {
                id_player: "Mat".to_string(),
                item: "sword".to_string(),
            },
            _ => Success::Move {
                id_player: "Mat".to_string(),
                new_room: "grenier".to_string(),
            }
        };
        Response::Success(result)
    }

    fn manage_other_command(
        &self,
        command: &Command,
        client: &ClientSession,
    ) -> Result<(), ServerError> {
        // let room = client.get_player_room();
        let room = "grenier".to_string();

        let response: Response = {
            // let mut world_lock = self.world.lock().unwrap();
            // world_lock.handle_command(command)
            self.match_command(command)
        };
        if let Response::Success(Success::Move {
            id_player: id,
            new_room: r,
        }) = &response
        {
            println!("{}, {}", id, r);
        }
        match response {
            // a voir avec ouda pour determiner un type commun a success et CommandError
            Response::Success(response) => {
                self.send_success(&response, client)?;
                self.manage_event_from_success(command, &response, client, &room)?;
            }
            Response::CommandError(response) => self.send_error(&response)?,
        }

        Ok(())
    }

    fn event_from_chat_command(
        scope: &MessageScope,
        message: &str,
        player_name: &str,
        room: &str,
    ) -> Event {
        let (event_scope, id_room) = match scope {
            MessageScope::Global => (EventScope::Global, None),
            MessageScope::Room => (EventScope::Room, Some(room)),
            MessageScope::Group => (EventScope::Group, None),
        };

        let data = create_data_chat(id_room, player_name, message);

        Event::Chat {
            scope: event_scope,
            data,
        }
    }

    fn manage_event_from_success(
        &self,
        command: &Command,
        success: &Success,
        client: &ClientSession,
        room: &str,
    ) -> Result<(), ServerError> {
        // let player_name = client.get_player_name();
        let player_name = "Mat".to_string();

        match success {
            Success::Connect { .. } | Success::Quit { .. } => {
                let count = 8; // pour linstant
                let event = CommandDispatcher::event_stat(count, &player_name);
                self.send_event(&event, client)?;
            }
            Success::Move { .. } => {
                // let new_room = client.get_player_room();
                let new_room = "grenier".to_string();
                let (enter, leave) = CommandDispatcher::event_move(&player_name, room, &new_room);
                self.send_event(&enter, client)?;
                self.send_event(&leave, client)?;
            }
            Success::GroupInvite { .. }
            | Success::GroupJoin { .. }
            | Success::GroupLeave { .. } => {
                if let Some(event) = CommandDispatcher::event_group(command, success, &player_name)
                {
                    self.send_event(&event, client)?;
                }
            }
            _ => return Ok(()),
        }

        Ok(())
    }

    fn event_move(player_name: &str, prec_room: &str, new_room: &str) -> (Event, Event) {
        (
            Event::PresenceEnter {
                scope: EventScope::Room,
                data: create_data_room(new_room, player_name),
            },
            Event::PresenceLeave {
                scope: EventScope::Room,
                data: create_data_room(prec_room, player_name),
            },
        )
    }

    fn event_group(command: &Command, success: &Success, player_name: &str) -> Option<Event> {
        match success {
            Success::GroupInvite { .. } => {
                if let Command::GroupCreate { name } = command {
                    Some(Event::Invite {
                        scope: EventScope::Group,
                        data: create_data_group(&name),
                    })
                } else {
                    None
                }
            }
            Success::GroupJoin { .. } => Some(Event::Join {
                scope: EventScope::Group,
                data: create_data_group(player_name),
            }),
            Success::GroupLeave { .. } => Some(Event::Leave {
                scope: EventScope::Group,
                data: create_data_group(player_name),
            }),
            _ => None,
        }
    }

    // avoir comment j'obtient de count!! peut etre dans WorldGame
    // il faut l'appeller si Success::Connect
    // ou bien disconncet
    fn event_stat(count: u16, player_name: &str) -> Event {
        Event::Players {
            scope: EventScope::Stats,
            data: create_players_data(count, player_name),
        }
    }

    fn send_event(&self, event: &Event, client: &ClientSession) -> Result<(), ServerError> {
        let (scope, message) = event.to_protocol();

        match scope {
            EventScope::Global | EventScope::Stats => self.global_send(&message)?,
            EventScope::Group => {}
            // {
            //     let group_id = client.get_player_group();
            //     self.group_send(&message, &group_id)?;
            // }
            EventScope::Room => {
                // let room = client.get_player_room();
                let room = "grenier".to_string();
                self.room_send(&message, &room)?;
            }
        }

        Ok(())
    }

    fn global_send(&self, message: &str) -> Result<(), ServerError> {
        let clients = self.clients.get_all_clients();

        for client in clients {
            if client.is_disconnecting() {
                continue;
            }
            client
                .enqueue_message(message.to_string())
                .map_err(ServerError::ChannelSend)?;
        }

        Ok(())
    }

    fn room_send(&self, message: &str, room_id: &str) -> Result<(), ServerError> {
        let clients = self.clients.get_clients_by_room(room_id);

        for client in clients {
            if client.is_disconnecting() {
                continue;
            }
            client
                .enqueue_message(message.to_string())
                .map_err(ServerError::ChannelSend)?;
        }

        Ok(())
    }

    //TODO: Comments/uncomment but group not treated
    // fn group_send(&self, message: &str, group_id: &str) -> Result<(), ServerError> {
    //     let clients = self.clients.get_clients_by_group(group_id);
    //
    //     for client in clients {
    //         if client.is_disconnecting() {
    //             continue;
    //         }
    //         client
    //             .enqueue_message(message.to_string())
    //             .map_err(ServerError::ChannelSend)?;
    //     }
    //
    //     Ok(())
    // }

    fn send_success(&self, success: &Success, client: &ClientSession) -> Result<(), ServerError> {
        let (player_id, message) = success.to_protocol().map_err(ServerError::Serialization)?;

        if let Some(client) = Some(client) {
            client
                .enqueue_message(message)
                .map_err(ServerError::ChannelSend)?;

            if matches!(success, Success::Quit { .. }) {
                client.request_disconnect();
            }
        }

        Ok(())
    }

    fn send_error(&self, error: &CommandError) -> Result<(), ServerError> {
        let (player_id, message) = error.to_protocol();

        if let Some(client) = self.clients.get_client(player_id) {
            client
                .enqueue_message(message)
                .map_err(ServerError::ChannelSend)?;
        }

        Ok(())
    }
}
