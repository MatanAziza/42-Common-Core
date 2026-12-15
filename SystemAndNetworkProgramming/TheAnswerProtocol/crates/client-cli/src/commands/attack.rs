use crate::push_status;
use crate::queue::*;
use crate::read_server::*;
use crate::user_input::push_print;
use crate::user_input::user_input;
use serde_json::{Value, from_str};
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn attack(
    stream: &mut TcpStream,
    target_npc: &mut String,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut npc_name = String::new();
    push_status("Attack".to_string(), print_queue.clone());
    if target_npc.is_empty() {
        push_print(
            "Who do you want to attack?\n".to_string(),
            print_queue.clone(),
        );
        user_input(&mut npc_name, Arc::clone(&input_queue));
        if npc_name.contains(" ") {
            return Ok("[ERROR] The NPC name can't contain spaces\n".to_string());
        } else if npc_name.is_empty() {
            return Ok("[ERROR] The NPC name can't be empty\n".to_string());
        }
        target_npc.push_str(npc_name.as_str());
    } else {
        npc_name.push_str(target_npc);
    }
    push_status("Fight".to_string(), print_queue.clone());
    if stream
        .write_all(format!("ATTACK {npc_name}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    if result.starts_with("ERR 404") {
        return Ok("[ERROR] There is no such NPC in this room!\r\n".to_string());
    } else if result.starts_with("ERR 405") {
        return Ok("[ERROR] The NPC you want to attack is not hostile!\r\n".to_string());
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    let data: HashMap<String, Value> = from_str(info).unwrap();
    let mut string = String::new();
    string.push_str(&format!("Your HP: {}\r\n", data["player_hp"]));
    string.push_str(&format!(
        "Damage inflicted this round: {}\r\n",
        data["damage"]
    ));
    string.push_str(&format!("{}'s HP: {}\r\n", npc_name, data["npc_hp"]));
    string.push_str(&format!(
        "{}'s next turn is '{}'\r\nWhat will you do ? Attack | Defend | Flee\r\n",
        npc_name,
        data["next_turn"].to_string().trim_matches('"')
    ));
    Ok(string)
}
