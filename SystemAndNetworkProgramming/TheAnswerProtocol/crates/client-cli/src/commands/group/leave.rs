use crate::queue::*;
use crate::read_server::*;
use crate::user_input::user_input;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn group_leave(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    let mut check = String::new();
    loop {
        print!("Are you sure ? [y/n] ");
        user_input(&mut check);
        match check.as_str() {
            "y" | "yes" | "" => break,
            "n" | "no" => return Ok("".to_string()),
            _ => continue,
        }
    }
    if stream.write_all("GROUP LEAVE\n".as_bytes()).is_err() {
        return Err("Lost connection with the server".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    if result.starts_with("ERR 401") {
        return Ok("ERROR: You can't leave: you don't belong to any group!".to_string());
    }
    Ok("You left your group!".to_string())
}
