use crate::queue::*;
use crate::read_server::*;
use crate::user_input::user_input;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn group_create(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    let mut group_name = String::new();
    let mut check = String::new();
    loop {
        println!("How do you want to name your group ?");
        user_input(&mut group_name);
        if group_name.is_empty() {
            return Ok("Error: Empty name.".to_string());
        }
        print!("Are you sure ? [y/n] ");
        user_input(&mut check);
        match check.to_lowercase().as_str() {
            "y" | "yes" | "" => break,
            "n" | "no" => return Ok("".to_string()),
            _ => {
                println!("Unknown command. try again.");
                continue;
            }
        }
    }
    if stream
        .write_all(format!("GROUP CREATE {group_name}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    if result.starts_with("ERR 201") {
        return Ok(format!(
            "ERROR: {group_name} already exists. Try another name!"
        ));
    } else if result.starts_with("ERR 402") {
        return Ok("ERROR: You already are in a group!".to_string());
    }
    let (_ok, info) = result.split_once('=').unwrap();
    Ok(format!("You created {}!", info.trim()).to_string())
}
