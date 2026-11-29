use crate::{read_server::read_server, user_input::user_input};
use std::io::Write;
use std::net::TcpStream;

pub fn take(stream: &mut TcpStream) -> Result<String, String> {
    let mut item_name = String::new();
    println!("Which item do you want to pick up?");
    user_input(&mut item_name);
    if stream
        .write_all(format!("TAKE {item_name}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server".to_string());
    }
    let result: String = read_server(stream)?;
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    if result.starts_with("ERR 404") {
        return Ok("ERROR: This item doesn't exist!".to_string());
    }
    let (_ok, info) = result.split_once('=').unwrap();
    Ok(format!("You picked '{}'!", info.trim()).to_string())
}
