use std::sync::{Mutex, Arc};
use crate::client_manager::ClientManager;
use crate::client_session::ClientSession;
use crate::error::ServerError;
use protocol::command::{Command, MessageScope};
use protocol::{success::Success, error::CommandError};
use protocol::event::{Event, EventScope, create_data_chat, create_data_room, create_data_group, create_players_data};

use serde_json::{from_str, Value};
use game::player::Player;
use game::character::Character;

// use game::game_world::GameWorld;

enum Response {
	Success,
	CommandError,
}
struct GameWorld {
    players: Vec<Arc<Player>>,
}

impl GameWorld {
    pub fn new() -> GameWorld {
        GameWorld { players: Vec::new(), }
    }

	pub fn add_player(&mut self, name: &str) -> Arc<Player> {
		let character = Character::new("player_1".to_string(), name.to_string(), "grenier".to_string());
		let player = Arc::new(Player::new(character));

		self.players.push(Arc::clone(&player));

		player
	}

	pub fn remove_player(&mut self, name: &str) {
		if let Some(id_player) = self.players.iter().position(|player| player.character.name == name) {
			self.players.remove(id_player);
		}
	}

	pub fn match_command(&self, command: &Command) -> Success {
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
                item: String::from(item)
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


    fn match_error(&self, command: &Command) -> CommandError {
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
            _ => CommandError::SendFailed {}
        };
        result
    }
}


pub struct CommandDispatcher {
	clients: Arc<ClientManager>,
	world: Mutex<GameWorld>,
}

impl CommandDispatcher {
	pub fn new(clients: Arc<ClientManager>) -> Self {
		CommandDispatcher {
			clients,
			world: Mutex::new(GameWorld::new())
		}
	}

	pub fn dispatch_command(&self, command: Command, client: Arc<ClientSession>) -> Result<(), ServerError> {

		match command{
			Command::Chat {..} => self.manage_chat_command(&command, Arc::clone(&client))?,
			Command::Connect { name } => self.manage_connect_command(&name, Arc::clone(&client))?,
			Command::Quit => self.manage_quit_command(Arc::clone(&client))?,
			_ => self.manage_other_command(&command, Arc::clone(&client))?,
		}

		Ok(())
	}

	fn manage_connect_command(&self, name: &str, client: Arc<ClientSession>) -> Result<(), ServerError> {

		// creer et ajouter le player a Gameworld
		// je match le retour de Gameworld 
			//si Success
				// je recupere le player dans game world grace a son name
				// client.add_player(player)
				// envoie de success 
				// gestion de l'event
			//si Error
				// envoie de error
		
		let mut world_lock = self.world.lock().unwrap();
		let player = world_lock.add_player(name);
		client.add_player(player);
		self.send_success(&Success::Connect, Arc::clone(&client))?;
		let count = world_lock.players.len(); // pour linstant ATTTENTION
		let event = CommandDispatcher::event_stat(count as u16, name);
		self.send_event(&event, Arc::clone(&client))?;

		Ok(())
	}

	fn manage_quit_command(&self, client: Arc<ClientSession>) -> Result<(), ServerError> {
		let player_name = client.get_player_name();

		// supprimer le player de Gameworld
		// envoie de success
		// envoie de l'evenement 

		let mut world_lock = self.world.lock().unwrap();
		world_lock.remove_player(&player_name);
		self.send_success(&Success::Quit, Arc::clone(&client))?;
		let count = world_lock.players.len(); // pour linstant ATTTENTION
		let event = CommandDispatcher::event_stat(count as u16, &player_name);
		self.send_event(&event, Arc::clone(&client))?;
		// on demande l'arret du thread

		Ok(())
	}

	fn manage_chat_command(&self, command: &Command, client: Arc<ClientSession>) -> Result<(), ServerError> {
		let player_name = client.get_player_name();
		let room = client.get_player_room();

		if let Command::Chat {scope, message} = command {
			let event = CommandDispatcher::event_from_chat_command(scope, message, &player_name, &room);

			self.send_event(&event, Arc::clone(&client))?;

			let success_chat = Success::Chat;

			self.send_success(&success_chat, Arc::clone(&client))?;
		}

		Ok(())
	}

	fn manage_other_command(&self, command: &Command, client: Arc<ClientSession>) -> Result<(), ServerError> {
		let room = client.get_player_room();

		let response = {
			let world_lock = self.world.lock().unwrap();
			// world_lock.handle_command(command)
			world_lock.match_command(command)
		};

		self.send_success(&response, Arc::clone(&client))?;
		self.manage_event_from_success(command, &response, Arc::clone(&client), &room)?;

		// match response { // a voir avec ouda pour determiner un type commun a success et CommandError 
		// 	Success => {
		// 		self.send_success(&response, Arc::clone(&client))?;
		// 		self.manage_event_from_success(command, &response, Arc::clone(&client), &room)?;
			// },
		// 	CommandError => self.send_error(&response, Arc::clone(&client))?,
		// }

		Ok(())
	}

	fn event_from_chat_command(
		scope: &MessageScope, 
		message: &str, 
		player_name: &str,
		room: &str
	) -> Event {
		let (event_scope, id_room) = match scope {
			MessageScope::Global => (EventScope::Global, None),
			MessageScope::Room => (EventScope::Room, Some(room)),
			MessageScope::Group => (EventScope::Group, None),
		};

		let data = create_data_chat(id_room, player_name, message);

		Event::Chat {scope: event_scope, data}
	}

	fn manage_event_from_success(
		&self, 
		command: &Command, 
		success: &Success, 
		client: Arc<ClientSession>, 
		room: &str) -> Result<(), ServerError> {
		let player_name = client.get_player_name();

		match success {
			Success::Move {..} => {
				let new_room = client.get_player_room();
				let (enter, leave) = CommandDispatcher::event_move(&player_name, room, &new_room);
				self.send_event(&enter, Arc::clone(&client))?;
				self.send_event(&leave, Arc::clone(&client))?;
			},
			Success::GroupInvite
			| Success::GroupJoin {..}
			| Success::GroupLeave => {
				if let Some(event) = CommandDispatcher::event_group(command, success, &player_name) {
					self.send_event(&event, Arc::clone(&client))?;
				}
			},
			_ => return Ok(()),
		}

		Ok(())
	}

	fn event_move(
		player_name: &str, 
		prec_room: &str, 
		new_room: &str
	) -> (Event, Event) {
		(Event::PresenceEnter {
			scope: EventScope::Room,
			data: create_data_room(new_room, player_name)},
		Event::PresenceLeave {
			scope: EventScope::Room,
			data: create_data_room(prec_room, player_name)})
	}

	fn event_group(
		command: &Command, 
		success: &Success, 
		player_name: &str
	) -> Option<Event> {
		match success {
			Success::GroupInvite => {
				if let Command::GroupCreate {name} = command {
					Some(Event::Invite {
						scope: EventScope::Group,
						data: create_data_group(&name),
					})
				} else {
					None
				}
			},
			Success::GroupJoin {..} => Some(Event::Join {
				scope: EventScope::Group,
				data: create_data_group(player_name)
			}),
			Success::GroupLeave => Some(Event::Leave {
				scope: EventScope::Group,
				data: create_data_group(player_name)
			}),
			_ => None,
		}
	}

	// avoir comment j'obtient de count!! peut etre dans WorldGame
	// il faut l'appeller si Success::Connect
	// ou bien disconncet
	fn event_stat(count: u16, player_name: &str) -> Event {
		Event::Players {scope: EventScope::Stats,
		data: create_players_data(count, player_name)}
	}

	fn send_event(&self, event: &Event, client: Arc<ClientSession>) -> Result<(), ServerError> {
		let (scope, message) = event.to_protocol();

		match scope {
			EventScope::Global
			|EventScope::Stats => self.global_send(&message)?,
			EventScope::Group => {
				let group_id = client.get_player_group();
				self.group_send(&message, group_id)?;
			}
			EventScope::Room => {
				let room = client.get_player_room();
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
			client.enqueue_message(message.to_string())
				.map_err(ServerError::ChannelSend)?;
		}

		Ok(())
	}

	fn room_send(&self, message: &str, room_id: &str) -> Result<(), ServerError>{
		let clients = self.clients.get_clients_by_room(room_id);

		for client in clients {
			if client.is_disconnecting() {
				continue;
			}
			client.enqueue_message(message.to_string())
				.map_err(ServerError::ChannelSend)?;
		}

		Ok(())
	}

	fn group_send(&self, message: &str, group_id: Option<String>) -> Result<(), ServerError> {
		if group_id.is_none() {
			return Ok(());
		}

		let clients = self.clients.get_clients_by_group(group_id);

		for client in clients {
			if client.is_disconnecting() {
				continue;
			}
			client.enqueue_message(message.to_string())
				.map_err(ServerError::ChannelSend)?;
		}

		Ok(())
	}

	fn send_success(&self, success: &Success, client: Arc<ClientSession>) -> Result<(), ServerError> {
		let message = success
			.to_protocol()
			.map_err(ServerError::Serialization)?;

		client.enqueue_message(message)
			.map_err(ServerError::ChannelSend)?;

		if matches!(success, Success::Quit) {
			client.request_disconnect();
		}

		Ok(())
	}

	fn send_error(&self, error: &CommandError, client: Arc<ClientSession>) -> Result<(), ServerError> {
		let message = error.to_protocol();

		client.enqueue_message(message)
			.map_err(ServerError::ChannelSend)?;

		Ok(())
	}
}
