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

pub fn quest(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut npc_name = String::new();
    push_status("Quest".to_string(), print_queue.clone());
    push_print(
        "Who are you asking a quest to?\n".to_string(),
        print_queue.clone(),
    );
    user_input(&mut npc_name, Arc::clone(&input_queue));
    if npc_name.contains(" ") {
        return Ok("[ERROR] The NPC name can't contain spaces\n".to_string());
    } else if npc_name.is_empty() {
        return Ok("[ERROR] The NPC name can't be empty\n".to_string());
    }
    if stream.write_all("QUEST {npc_name}\n".as_bytes()).is_err() {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    if result.starts_with("ERR 404") {
        return Ok("[ERROR] There is no such NPC in this room!\n".to_string());
    } else if result.starts_with("ERR 406") {
        return Ok("[ERROR] This NPC has no quest for you!\n".to_string());
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    let data: HashMap<String, Value> = from_str(info).unwrap();
    if data["status"] != "available" {
        return Ok("{npc_name} dont have a quest for you!\n".to_string());
    }
    let mut string = String::new();
    string.push_str(&format!(
        "Quest '{}':\r\n",
        data["quest_id"].to_string().trim_matches('"')
    ));
    string.push_str(&format!(
        " - {}\r\n",
        data["description"].to_string().trim_matches('"')
    ));
    string.push_str(&format!(
        "Reward: {}\r\n",
        data["reward"].to_string().trim_matches('"')
    ));
    if string.is_empty() {
        return Ok("No quests at the moment ...\n".to_string());
    }
    Ok(string)
}
