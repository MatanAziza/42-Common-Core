use crate::queue::*;
use crate::read_server::read_queue;
use crate::user_input::push_print;
use serde_json::Value;
use serde_json::from_str;
use std::collections::HashMap;
use std::sync::Arc;

fn split_type_data(event: String) -> (String, String) {
    let mut index = event.len();
    for (i, c) in event.char_indices() {
        if !c.is_uppercase() && c != ' ' {
            index = i;
            break;
        }
    }
    let (a, b) = event.split_at(index);
    (a.to_string(), b.to_string())
}

fn match_event(event: String) -> String {
    let mut result = String::new();
    let (mut typ, data) = split_type_data(event.trim_prefix("EVT ").to_string());
    typ.pop();
    let (e_type, e_data) = (typ.as_str(), data.as_str());
    match e_type {
        "ROOM PRESENCE ENTER" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!("{} has entered {}", info["player"], info["id"]))
        }
        "ROOM PRESENCE LEAVE" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!("{} has left {}", info["player"], info["id"]))
        }
        "ROOM CHAT" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "[{}] {}: {}",
                info["id_room"], info["player"], info["message"]
            ))
        }
        "GLOBAL CHAT" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "[World] {}: {}\n",
                info["player"], info["message"]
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
                info["group_name"], info["player"], info["message"]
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

pub fn events(queue: Arc<ResponseQueue>, print_queue: Arc<ResponseQueue>) {
    // use std::{thread::sleep, time};
    loop {
        // sleep(time::Duration::from_secs(500));
        // let result =
        //     match_event(r#"EVT GLOBAL CHAT {"player":"Mat", "message": "Hello guys"}"#.to_string());
        // push_print(result, print_queue.clone());
        let result = read_queue(Arc::clone(&queue)).unwrap();
        if result.is_empty() {
            break;
        }
        push_print(match_event(result), Arc::clone(&print_queue));
    }
}
