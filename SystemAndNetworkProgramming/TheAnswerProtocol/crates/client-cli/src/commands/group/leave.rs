use crate::{read_server::read_server, user_input::user_input};
use std::io::Write;
use std::net::TcpStream;

pub fn group_leave(stream: &mut TcpStream) -> Result<String, String> {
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
    let result: String = read_server(stream)?;
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    if result.starts_with("ERR 401") {
        return Ok("ERROR: You can't leave: you don't belong to any group!".to_string());
    }
    Ok("You left your group!".to_string())
}
