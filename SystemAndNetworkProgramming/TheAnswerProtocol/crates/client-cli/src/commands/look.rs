use crate::queue::*;
use crate::read_server::read_queue;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

#[derive(Debug, Deserialize, Serialize)]
struct Room {
    id: String,
    name: String,
    description: String,
    exits: HashMap<String, String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RoomState {
    room: Room,
    players: Vec<String>,
    items: Vec<String>,
    npcs: Vec<String>,
}

pub fn look(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    let string = r#"{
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
                        }"#;

    if stream.write_all("LOOK\n".as_bytes()).is_err() {
        return Err("Lost connection with the server".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    println!("{info}");
    // TODO: Ask Anna to replace her template by mine
    use serde_json::from_str;
    let data: RoomState = from_str(string).unwrap();

    let mut exits = String::new();
    for (k, v) in &data.room.exits {
        exits.push_str(&format!("\n- {k}: {v}"));
    }
    let mut players = String::new();
    for player in &data.players {
        players.push_str(&format!("\n- {player}"));
    }
    let mut items = String::new();
    for item in &data.items {
        items.push_str(&format!("\n- {item}"));
    }
    let mut npcs = String::new();
    for npc in &data.npcs {
        npcs.push_str(&format!("\n- {npc}"));
    }
    let (name, desc) = (data.room.name, data.room.description);
    Ok(format!(
        "{name}:\n{desc}\n\nExits:{exits}\n\nPlayers:{players}\n\nItems:{items}\n\nNPCs:{npcs}
        "
    ))
}
