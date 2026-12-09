use crate::client_manager::ClientManager;
use crate::client_session::ClientSession;
use crate::error::ServerError;
use game::room::Room;
// use game::game_world::GameWorld;
use protocol::command::{Command, MessageScope};
use protocol::event::{
    Event, EventScope, create_data_chat, create_data_group, create_data_room, create_players_data,
};
use protocol::success;
use protocol::{error::CommandError, success::Success};
use serde_json::{from_str, to_string, Value};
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
        let player_name = "Mat".to_string();
        // let room = client.get_player_room();
        let room = "grenier".to_string();

        if let Command::Chat { scope, message } = command {
            let success= self.match_command(command);
            self.send_success(&success, client)?;
            let event =
                CommandDispatcher::event_from_chat_command(scope, message, &player_name, &room);

            self.send_event(&event, client)?;

        }

        Ok(())
    }

    fn match_command(&self, command: &Command) -> Success {
        let id_player = "Mat".to_string();
        let result: Success = match command {
            Command::Attack { .. } => Success::Attack {
                id_player,
                data: from_str::<Value>(
                    r#"{
                        "player_hp": 80,
                        "npc_hp": 75,
                        "damage": 10,
                        "next_turn": "attack",
                        "status": "fight"
                        }"#
                ).unwrap(),
            },
            Command::Chat { .. } => Success::Chat {
                id_player
            },
            Command::Connect { .. } => Success::Connect {
                id_player
            },
            Command::Defend { .. } => Success::Defend {
                id_player,
                data: from_str::<Value>(
                    r#"{
                        "player_hp": 80,
                        "npc_hp": 75,
                        "damage": 10,
                        "next_turn": "attack"
                        "status": "fight"
                        }"#
                ).unwrap(),
            },
            Command::Drop { item } => Success::Drop {
                id_player,
                item: String::from(item)
            },
            Command::Flee => Success::Defend {
                id_player,
                data: from_str::<Value>(
                    r#"{
                        "player_hp": 80,
                        "status": "safe"
                        }"#
                ).unwrap(),
            },
            Command::GroupCreate { name } => Success::GroupCreate { 
                id_player,
                name: String::from(name)
            },
            Command::GroupInvite { .. } => Success::GroupInvite {
                id_player
            },
            Command::GroupJoin { name } => Success::GroupJoin {
                id_player,
                name: String::from(name)
            },
            Command::GroupLeave { .. } => Success::GroupLeave {
                id_player
            },
            Command::Inventory => Success::Inventory {
                id_player,
                data: from_str::<Value>(
                    r#"["item.loaf", "item.beer"]"#
                ).unwrap()
            },
            Command::Look  => Success::Look {
                id_player,
                data: from_str::<Value>(
                    r#"{
                            "room": {
                                "id": "room_tavern",
                                "name": "The Melting Lion",
                                "description": "A crowded tavern, gathering all the town's special Guard",
                                "exits": {
                                    "north": "room.place",
                                    "south": "room.washroom"
                                    }
                                },
                            "players": ["Anna", "Ouda"],
                            "items":["Beer Chop", "Pork Slice"],
                            "npcs":["npc.barman"]
                        }"#).unwrap()},
            Command::Move { .. } => Success::Move {
                id_player: "Mat".to_string(),
                new_room: "grenier".to_string(),
            },
            Command::Quest { .. } => Success::Quest {
                id_player,
                data: from_str::<Value>(
                    r#"{
                        "quest_id": "fetch_herbs",
                        "description": "Bring me 3 healing herbs",
                        "reward": "gold_coin",
                        "status": "available"
                        }"#
                ).unwrap()
            },
            Command::Quests => Success::Quests {
                id_player,
                data: from_str::<Value>(
                    r#"[
                    {
                        "quest_id": "fetch_herbs",
                        "status": "active",
                        "progress": "1/3"
                    },
                    {
                        "quest_id": "defeat_goblin",
                        "status": "completed"
                    }
                    ]"#
                ).unwrap()
            },
            Command::Quit => Success::Quit {
                id_player
            },
            Command::Status => Success::Status {
                id_player,
                data: from_str::<Value>(
                    r#"{
                        "hp": 80, 
                        "max_hp": 100,
                        "status": "healthy"
                        }"#
                ).unwrap()
            },
            Command::Take { .. } => Success::Take {
                id_player: "Mat".to_string(),
                item: "sword".to_string(),
            },
            Command::Talk { .. } => Success::Talk {
                id_player,
                msg: "Hello Adventurer !".to_string()
            },
            Command::Who => Success::Who {
                id_player,
                players: 5
            }
        };
        result
    }


    fn match_error(&self, command: &Command) -> CommandError {
        let id_player = "Mat".to_string();
        let result: CommandError = match command {
            // Command::Attack { .. } => CommandError::NpcNotFound { id_player },
            // Command::Attack { .. } => CommandError::NpcNotHostile { id_player },
            // Command::Connect { .. } => CommandError::NameInUse { id_player },
            // Command::Defend { .. } => ,
            // Command::Drop { ..} => CommandError::ItemNotInInventory { id_player },
            // Command::Flee => ,
            // Command::GroupCreate { .. } => CommandError::NameInUse { id_player },
            // Command::GroupCreate { .. } => CommandError::AlreadyInGroup { id_player },
            // Command::GroupInvite { .. } => CommandError::NotInGroup { id_player },
            // Command::GroupInvite { .. } => CommandError::AlreadyInGroup { id_player },
            // Command::GroupInvite { .. } => CommandError::ItemNotFound { id_player },
            // Command::GroupJoin { .. } => CommandError::AlreadyInGroup { id_player },
            // Command::GroupJoin { .. } => CommandError::ItemNotFound { id_player },
            // Command::GroupLeave { .. } => CommandError::NotInGroup { id_player },
            // Command::Move { .. } => CommandError::NoExit { id_player },
            // Command::Quest { .. } => CommandError::NoQuestAvailable { id_player },
            // Command::Quest { .. } => CommandError::NpcNotFound { id_player },
            // Command::Take { .. } => CommandError::ItemNotFound { id_player },
            // Command::Talk { .. } => CommandError::NpcNotFound { id_player },
            _ => CommandError::SendFailed { id_player }
        };
        result
    }

    fn manage_other_command(
        &self,
        command: &Command,
        client: &ClientSession,
    ) -> Result<(), ServerError> {
        // let room = client.get_player_room();
        // let room = "grenier".to_string();

        // if let Command::Connect { .. } = command {
            let success: Success = self.match_command(command);
            self.send_success(&success, client)?;
        // } else {
        //     let error = self.match_error(command);
        //     self.send_error(&error, client);
        // }
        // self.manage_event_from_success(command, &success, client, &room)?;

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

        println!("before queue: {message:?}");
        client
            .enqueue_message(message)
            .map_err(ServerError::ChannelSend)?;
        println!("enqueued");
        if matches!(success, Success::Quit { .. }) {
            client.request_disconnect();
        }

        Ok(())
    }

    fn send_error(&self, error: &CommandError, client: &ClientSession) -> Result<(), ServerError> {
        let (player_id, message) = error.to_protocol();

        client
            .enqueue_message(message)
            .map_err(ServerError::ChannelSend)?;

        Ok(())
    }
}
