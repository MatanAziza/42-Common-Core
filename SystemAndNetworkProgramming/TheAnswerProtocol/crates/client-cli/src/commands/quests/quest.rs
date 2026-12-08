use crate::queue::*;
use crate::read_server::*;
use crate::user_input::user_input;
use serde_json::{Value, from_str};
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn quest(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    let mut npc_name = String::new();
    println!("Who are you asking a quest to?");
    user_input(&mut npc_name);
    if stream.write_all("QUEST {npc_name}\n".as_bytes()).is_err() {
        return Err("Lost connection with the server".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    if result.starts_with("ERR 404") {
        return Ok("ERROR: There is no such NPC in this room!".to_string());
    } else if result.starts_with("ERR 406") {
        return Ok("ERROR: This NPC has no quest for you!".to_string());
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    let data: HashMap<String, Value> = from_str(info).unwrap();
    if data["status"] != "available" {
        return Ok("{npc_name} dont have a quest for you!".to_string());
    }
    let mut string = String::new();
    string.push_str(&format!(
        "Quest '{}':\n",
        data["quest_id"].to_string().trim_matches('"')
    ));
    string.push_str(&format!(
        " - {}\n",
        data["description"].to_string().trim_matches('"')
    ));
    string.push_str(&format!(
        "Reward: {}\n",
        data["reward"].to_string().trim_matches('"')
    ));
    if string.is_empty() {
        return Ok("No quests at the moment ...".to_string());
    }
    Ok(string)
}
