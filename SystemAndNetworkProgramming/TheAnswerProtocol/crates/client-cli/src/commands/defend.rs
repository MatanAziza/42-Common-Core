use crate::queue::*;
use crate::read_server::*;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn defend(
    stream: &mut TcpStream,
    target_npc: &str,
    queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    if target_npc.is_empty() {
        return Ok("You're not in a fight right now!\n".to_string());
    }
    if stream
        .write_all(format!("DEFEND {target_npc}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    Ok(format!("{}\n", info.trim()))
}
