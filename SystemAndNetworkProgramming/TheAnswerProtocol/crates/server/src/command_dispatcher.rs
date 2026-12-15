use crate::client_manager::ClientManager;
use std::thread;
use crate::client_session::ClientSession;
use crate::error::ServerError;
// use game::game_world::GameWorld;
use protocol::command::{Command, MessageScope};
use protocol::event::{
    Event, EventScope, create_data_chat, create_data_group, create_data_room, create_players_data,
};
use protocol::{error::CommandError, success::Success};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use serde_json::{from_str, Value};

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

enum Resultt {
    Good(Success),
    Bad(CommandError)
}

pub struct CommandDispatcher {
    clients: Arc<ClientManager>,
    world: Mutex<GameWorld>,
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
        let clone = client.clone();
        match command {
            Command::Chat { .. } => self.manage_chat_command(&command, clone)?,
            _ => self.manage_other_command(&command, clone)?,
        }

        Ok(())
    }


    fn match_command(&self, command: &Command) -> Success {
        let result: Success = match command {
            Command::Attack { .. } => Success::Attack {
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
            },
            Command::Connect { .. } => Success::Connect {
            },
            Command::Defend { .. } => Success::Defend {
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
                item: String::from(item)
            },
            Command::Flee => Success::Defend {
                data: from_str::<Value>(
                    r#"{
                        "player_hp": 80,
                        "status": "safe"
                        }"#
                ).unwrap(),
            },
            Command::GroupCreate { name } => Success::GroupCreate { 
                name: String::from(name)
            },
            Command::GroupInvite { .. } => Success::GroupInvite {
            },
            Command::GroupJoin { name } => Success::GroupJoin {
                name: String::from(name)
            },
            Command::GroupLeave { .. } => Success::GroupLeave {
            },
            Command::Inventory => Success::Inventory {
                data: from_str::<Value>(
                    r#"["item.loaf", "item.beer"]"#
                ).unwrap()
            },
            Command::Look  => Success::Look {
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
                new_room: "grenier".to_string(),
            },
            Command::Quest { .. } => Success::Quest {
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
            },
            Command::Status => Success::Status {
                data: from_str::<Value>(
                    r#"{
                        "hp": 80, 
                        "max_hp": 100,
                        "status": "healthy"
                        }"#
                ).unwrap()
            },
            Command::Take { item } => Success::Take {
                item: String::from(item),
            },
            Command::Talk { .. } => Success::Talk {
                msg: "Hello Adventurer !".to_string()
            },
            Command::Who => Success::Who {
                players: 5
            }
        };
        result
    }


    fn match_error(&self, command: &Command) -> Resultt {
        let result: Resultt = match command {
            Command::Attack { .. } => Resultt::Bad(CommandError::NpcNotFound {}),
            // Command::Attack { .. } => Resultt::Bad(CommandError::NpcNotHostile {}),
            Command::Connect { .. } => Resultt::Good(Success::Connect),
            // Command::Defend { .. } => Resultt::Bad(Comm),
            Command::Drop { ..} => Resultt::Bad(CommandError::ItemNotInInventory {}),
            // Command::Flee => Resultt::Bad(),
            Command::GroupCreate { .. } => Resultt::Bad(CommandError::NameInUse {}),
            // Command::GroupCreate { .. } => Resultt::Bad(CommandError::AlreadyInGroup {}),
            // Command::GroupInvite { .. } => Resultt::Bad(CommandError::NotInGroup {}),
            // Command::GroupInvite { .. } => Resultt::Bad(CommandError::AlreadyInGroup {}),
            Command::GroupInvite { .. } => Resultt::Bad(CommandError::ItemNotFound {}),
            Command::GroupJoin { .. } => Resultt::Bad(CommandError::AlreadyInGroup {}),
            // Command::GroupJoin { .. } => Resultt::Bad(CommandError::ItemNotFound {}),
            Command::GroupLeave => Resultt::Bad(CommandError::NotInGroup {}),
            Command::Move { .. } => Resultt::Bad(CommandError::NoExit {}),
            Command::Quest { .. } => Resultt::Bad(CommandError::NoQuestAvailable {}),
            // Command::Quest { .. } => Resultt::Bad(CommandError::NpcNotFound {}),
            Command::Take { .. } => Resultt::Bad(CommandError::ItemNotFound {}),
            Command::Talk { .. } => Resultt::Bad(CommandError::NpcNotFound {}),
            _ => Resultt::Bad(CommandError::SendFailed {})
        };
        result
    }

    fn manage_chat_command(
        &self,
        command: &Command,
        client: Arc<ClientSession>,
    ) -> Result<(), ServerError> {
        // let player_name = client.get_player_name();
        let player_name = "M";
        // let room = client.get_player_room();
        let room = "grenier".to_string();

        if let Command::Chat { scope, message } = command {
            let event =
                CommandDispatcher::event_from_chat_command(scope, message, &player_name, &room);


            let success_chat = Success::Chat;

            self.send_success(&success_chat, client.clone())?;
            thread::sleep(Duration::new(0, 100000000));
            self.send_event(&event, client.clone())?;
        }

        Ok(())
    }

    fn manage_other_command(
        &self,
        command: &Command,
        client: Arc<ClientSession>,
    ) -> Result<(), ServerError> {
        // let room = client.get_player_room();
        let room = "grenier".to_string();

        // let response = match self.match_error(command){
        //     // let mut world_lock = self.world.lock().unwrap();
        //     // world_lock.handle_command(command)
        //     Resultt::Good(success) => {
        //         self.send_success(&success, client.clone());
        //         thread::sleep(Duration::new(0, 100000000));
        //         self.manage_event_from_success(command, &success, client.clone(), &room);
        //         Ok(())
        //     }
        //     Resultt::Bad(error) => self.send_error(&error, &client)
        // };

        let response = self.match_command(command);
        // match response {
            // a voir avec ouda pour determiner un type commun a success et CommandError
            // Success => {
            self.send_success(&response, client.clone())?;
            // self.send_error(&response, &client);
            thread::sleep(Duration::new(0, 100000000));
            self.manage_event_from_success(command, &response, client.clone(), &room)?;
            // }
            // CommandError => self.send_error(&response, client)?,
        // }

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
        client: Arc<ClientSession>,
        room: &str,
    ) -> Result<(), ServerError> {
        // let player_name = client.get_player_name();
        let player_name = "M";

        match success {
            Success::Connect { .. } | Success::Quit { .. } => {
                let count = 8; // pour linstant ATTTENTION
                let event = CommandDispatcher::event_stat(count, &player_name);
                self.send_event(&event, client)?;
                // ATTENTION SI SUCCES COMMAND AJOUTER PLAYER A CLEINT !!!!!!! (donc le recuprer dans GameWorld avec son id)
            }
            Success::Move { .. } => {
                // let new_room = client.get_player_room();
                let new_room = "grenier".to_string();
                let (enter, leave) = CommandDispatcher::event_move(&player_name, room, &new_room);
                self.send_event(&enter, client.clone())?;
                thread::sleep(Duration::new(0, 10000000));
                self.send_event(&leave, client.clone())?;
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

    fn send_event(&self, event: &Event, client: Arc<ClientSession>) -> Result<(), ServerError> {
        let (scope, message) = event.to_protocol();

        match scope {
            EventScope::Global | EventScope::Stats => self.global_send(&message)?,
            EventScope::Group => {
                // let group_id = client.get_player_group();
                // let group_id = "LesTocards".to_string();
                // self.group_send(&message, &group_id)?;
            }
            EventScope::Room => {
                // let room = client.get_player_room();
                let room = "grenier".to_string();
                let mut v: Vec<Arc<ClientSession>> = Vec::new();
                v.push(client.clone());
                self.room_send(&message, &room, &v)?;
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

    fn room_send(&self, message: &str, room_id: &str, clients: &Vec<Arc<ClientSession>>) -> Result<(), ServerError> {
        // let clients = self.clients.get_clients_by_room(room_id);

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

    fn send_success(&self, success: &Success, client: Arc<ClientSession>) -> Result<(), ServerError> {
        let message = success.to_protocol().map_err(ServerError::Serialization)?;

        client
            .enqueue_message(message)
            .map_err(ServerError::ChannelSend)?;

        if matches!(success, Success::Quit) {
            client.request_disconnect();
        }

        Ok(())
    }

    fn send_error(&self, error: &CommandError, client: &ClientSession) -> Result<(), ServerError> {
        let message = error.to_protocol();

        client
            .enqueue_message(message)
            .map_err(ServerError::ChannelSend)?;

        Ok(())
    }
}
