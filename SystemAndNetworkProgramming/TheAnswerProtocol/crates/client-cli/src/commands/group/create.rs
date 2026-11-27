use crate::{read_server::read_server, user_input::user_input};
use std::io::Write;
use std::net::TcpStream;

pub fn group_create(stream: &mut TcpStream) -> Result<String, String> {
    let mut group_name = String::new();
    let mut check = String::new();
    loop {
        loop {
            println!("How do you want to name your group ?");
            user_input(&mut group_name);
            print!("Are you sure ? [y/n] ");
            user_input(&mut check);
            match check.as_str() {
                "y" | "yes" | "" => break,
                _ => continue,
            }
        }
        if stream
            .write_all(format!("GROUP CREATE {group_name}\n").as_bytes())
            .is_err()
        {
            return Err("Lost connection with the server".to_string());
        }
        let result: String = read_server(stream)?;
        if result.is_empty() {
            return Err("Lost connection with the server".to_string());
        }
        if result.starts_with("ERR 201") {
            println!("ERROR: {group_name} already exists. Try another name!");
            continue;
        }
        let (_ok, info) = result.split_once('=').unwrap();
        return Ok(format!("You created {}!", info.trim()).to_string());
    }
}
