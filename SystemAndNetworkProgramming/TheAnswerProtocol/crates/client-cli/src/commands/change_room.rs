use crate::{read_server::read_server, user_input::user_input};
use std::io::Write;
use std::net::TcpStream;

pub fn change_room(stream: &mut TcpStream) -> Result<String, String> {
    let mut raw_dir = String::new();
    loop {
        println!("Which direction do you want to move to ?");
        user_input(&mut raw_dir);
        let dir = match raw_dir.to_lowercase().as_str() {
            "n" | "north" => "North".to_string(),
            "s" | "south" => "South".to_string(),
            "e" | "east" => "East".to_string(),
            "w" | "west" => "West".to_string(),
            _ => {
                print!("Not a valid direction. Try again!");
                return Ok("".to_string());
            }
        };
        if stream
            .write_all(format!("MOVE {dir}\n").as_bytes())
            .is_err()
        {
            return Err("Lost connection with the server".to_string());
        }
        let result: String = read_server(stream)?;
        if result.is_empty() {
            return Err("Lost connection with the server".to_string());
        }
        if result.starts_with("ERR 301") {
            println!("The direction you moved to has no exits. Try again!");
            continue;
        }
        let (_ok, info) = result.split_once('=').unwrap();
        return Ok(format!("You moved into the {info}").to_string());
    }
}
