use crate::threads::*;
use serde_json::{Value, from_str};
use std::{collections::HashMap, sync::Arc};

use crate::{queue_ops::push_print, queue_ops::wait_queue, threads::ResponseQueue};

fn split_type_data(event: String) -> (String, String) {
    let mut index = event.len();
    for (i, c) in event.char_indices() {
        if !c.is_uppercase() && c != ' ' {
            index = i;
            break;
        }
    }
    let (a, b) = event.split_at(index);
    // let (mut aa, bb) = (a.to_string(), b.to_string());
    // aa.pop();
    // (aa, bb)
    (a.to_string(), b.to_string())
}

fn match_event(event: String) -> String {
    let mut result = String::new();
    let (mut typ, data) = split_type_data(event.trim_prefix("EVT ").to_string());
    typ.pop();
    let (e_type, e_data) = (typ.as_str(), data.as_str());
    // println!("{e_type:?}, {e_data:?}");
    match e_type {
        "ROOM PRESENCE ENTER" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "{} has entered {}\n",
                info["player"].as_str().unwrap(),
                info["id"].as_str().unwrap()
            ))
        }
        "ROOM PRESENCE LEAVE" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "{} has left {}\n",
                info["player"].as_str().unwrap(),
                info["id"].as_str().unwrap()
            ))
        }
        "ROOM CHAT" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "\r[{}] {}: {}\n",
                info["id_room"].as_str().unwrap(),
                info["player"].as_str().unwrap(),
                info["message"].as_str().unwrap()
            ))
        }
        "GLOBAL CHAT" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "\r[World] {}: {}\n",
                info["player"].as_str().unwrap(),
                info["message"].as_str().unwrap()
            ));
        }
        "GROUP INVITE" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "{} invited you to the group '{}'\n",
                info["player_name"].as_str().unwrap(),
                info["group_name"].as_str().unwrap()
            ));
        }
        "GROUP JOIN" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "{} joined your group\n",
                info["player_name"].as_str().unwrap()
            ));
        }
        "GROUP LEAVE" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "{} left your group\n",
                info["player_name"].as_str().unwrap()
            ));
        }
        "GROUP CHAT" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            result.push_str(&format!(
                "\r[{}] {}: {}\n",
                info["group_name"].as_str().unwrap(),
                info["player"].as_str().unwrap(),
                info["message"].as_str().unwrap()
            ));
        }
        "STATS" => {
            let info: HashMap<String, Value> = from_str(e_data).unwrap();
            let (count, player) = (&info["count"], &info["player"]);
            result.push_str(&format!("{player} has connected. Player count: {count}\n"))
        }
        _ => return result,
    };

    result
}

pub fn events(queue: Arc<ResponseQueue>, print_queue: Arc<ResponseQueue>) {
    // use std::{thread::sleep, time};
    loop {
        let result = wait_queue(Arc::clone(&queue)).unwrap();
        if result.is_empty() {
            break;
        }
        let event = match_event(result);
        push_print(
            format!("\r{}[EVENT]{Reset} {event}", Bold + Yellow),
            Arc::clone(&print_queue),
        );
    }
}
