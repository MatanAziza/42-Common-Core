use crate::queue::*;
use crate::read_server::*;
use crate::user_input::user_input;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn talk(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    let mut npc_name = String::new();
    println!("Who do you want to talk to?");
    user_input(&mut npc_name);
    if stream
        .write_all(format!("TALK {npc_name}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    if result.starts_with("ERR 404") {
        return Ok("ERROR: There is no such NPC in this room!".to_string());
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    Ok(format!("{}: {}", npc_name, info.trim()).to_string())
}
