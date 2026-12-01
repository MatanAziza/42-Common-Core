use crate::queue::*;
use crate::read_server::*;
use crate::user_input::user_input;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn attack(
    stream: &mut TcpStream,
    target_npc: &mut String,
    queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut npc_name = String::new();
    if target_npc.is_empty() {
        println!("Who do you want to attack?");
        user_input(&mut npc_name);
        target_npc.push_str(npc_name.as_str());
    } else {
        npc_name.push_str(target_npc);
    }
    if stream
        .write_all(format!("ATTACK {npc_name}\n").as_bytes())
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
    } else if result.starts_with("ERR 405") {
        return Ok("ERROR: The NPC you want to attack is not hostile!".to_string());
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    Ok(format!("{}", info.trim()).to_string())
}
