use crate::queue::*;
use crate::read_server::*;
use crate::user_input::user_input;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn chat(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    let mut scope = String::new();
    println!("Where do you want to send your message (Global/Room/Group)?");
    user_input(&mut scope);
    scope = scope.to_uppercase();
    let mut message: String = match scope.as_str() {
        "GLOBAL" | "ROOM" | "GROUP" => String::new(),
        _ => return Ok("Error: Wrong scope format.".to_string()),
    };
    println!("What's your message ?");
    user_input(&mut message);
    if message.len() > 128 {
        return Ok("Error: Message too long.".to_string());
    }
    if message.is_empty() {
        return Ok("Error: Empty message.".to_string());
    }
    if stream
        .write_all(format!("CHAT {scope} {message}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    Ok("".to_string())
}
