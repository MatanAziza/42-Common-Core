use crate::queue::*;
use crate::read_server::read_queue;
use serde_json::Value;
use serde_json::from_str;
use std::collections::HashMap;
use std::sync::Arc;

fn match_event(event: String) -> String {
    let mut result = String::new();
    let (e_type, e_data) = event.trim_prefix("EVT ").rsplit_once(' ').unwrap();
    match e_type {
        "ROOM PRESENCE ENTER" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!("{} has entered {}", info["player"], info["id"]))
        }
        "ROOM PRESENCE LEAVE" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "{} has left {}",
                info["player_name"], info["room_name"]
            ))
        }
        "ROOM CHAT" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "[{}] {}: {}",
                info["room_name"], info["player_name"], info["message"]
            ))
        }
        "GLOBAL CHAT" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "[World] {}: {}",
                info["player_name"], info["message"]
            ));
        }
        "GROUP INVITE" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "{} invited you to the group '{}'",
                info["player_name"], info["group_name"]
            ));
        }
        "GROUP JOIN" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!("{} joined your group", info["player_name"]));
        }
        "GROUP LEAVE" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!("{} left your group", info["player_name"]));
        }
        "GROUP CHAT" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "[{}] {}: {}",
                info["group_name"], info["player_name"], info["message"]
            ));
        }
        "PLAYERS" => {
            let count: i32 = e_data.split_once('=').unwrap().1.parse().unwrap();
            result.push_str(&format!("A new player connected. Player count: {count}"))
        }
        _ => return result,
    };

    result
}

pub fn events(queue: Arc<ResponseQueue>) {
    loop {
        let result = read_queue(Arc::clone(&queue)).unwrap();
        if result.is_empty() {
            break;
        }
        println!("{}", match_event(result));
    }
}
