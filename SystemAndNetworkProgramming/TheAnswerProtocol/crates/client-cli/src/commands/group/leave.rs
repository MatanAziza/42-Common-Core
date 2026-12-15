use crate::push_status;
use crate::queue::*;
use crate::read_server::*;
use crate::user_input::push_print;
use crate::user_input::user_input;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn group_leave(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut check = String::new();
    push_status("Group Leave".to_string(), print_queue.clone());
    push_print("Are you sure ? [y/n] \n".to_string(), print_queue.clone());
    user_input(&mut check, Arc::clone(&input_queue));
    match check.to_lowercase().as_str() {
        "y" | "yes" | "" => {}
        "n" | "no" => return Ok("".to_string()),
        _ => return Ok("Unknown command. try again.\n".to_string()),
    }
    if stream.write_all("GROUP LEAVE\n".as_bytes()).is_err() {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    if result.starts_with("ERR 401") {
        return Ok("[ERROR] You can't leave: you don't belong to any group!\n".to_string());
    }
    Ok("You left your group!\n".to_string())
}
