use crate::queue::*;
use crate::read_server::*;
use serde_json::{Value, from_str};
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn list_quests(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    if stream.write_all("QUESTS\n".as_bytes()).is_err() {
        return Err("Lost connection with the server".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    let data: Vec<HashMap<String, String>> = from_str(info).unwrap();
    let mut string = String::new();
    for quest in &data {
        let progress: String = match quest["status"].as_str() {
            "completed" => "completed".to_string(),
            _ => quest["progress"].to_string(),
        };
        string.push_str(&format!(
            "Quest '{}' completion: {}\n",
            quest["quest_id"], progress
        ));
    }
    Ok(string)
}
