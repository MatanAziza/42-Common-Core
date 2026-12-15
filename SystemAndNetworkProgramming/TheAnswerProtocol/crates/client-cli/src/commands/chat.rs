use crate::push_print;
use crate::push_status;
use crate::queue::*;
use crate::read_server::*;
use crate::user_input::user_input;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn chat(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut scope = String::new();
    push_status("Chat".to_string(), print_queue.clone());
    push_print(
        "Where do you want to send your message (Global/Room/Group)?\n".to_string(),
        print_queue.clone(),
    );
    user_input(&mut scope, Arc::clone(&input_queue));
    scope = scope.to_uppercase();
    let mut message: String = match scope.as_str() {
        "GLOBAL" | "ROOM" | "GROUP" => String::new(),
        _ => return Ok("[ERROR] Wrong scope format.\n".to_string()),
    };
    let mut capped: String = String::new();
    for c in scope.to_lowercase().chars() {
        if capped.is_empty() {
            capped.push(c.to_ascii_uppercase());
        } else {
            capped.push(c);
        }
    }
    push_status(format!("{} Chat", capped), print_queue.clone());
    push_print("What's your message ?\n".to_string(), print_queue.clone());
    user_input(&mut message, Arc::clone(&input_queue));
    if message.len() > 128 {
        return Ok("[ERROR] Message too long.\n".to_string());
    }
    if message.is_empty() {
        return Ok("[ERROR] Empty message.\n".to_string());
    }
    if stream
        .write_all(format!("CHAT {scope} {message}\r\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    Ok("\n".to_string())
}
