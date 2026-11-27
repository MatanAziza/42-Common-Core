use crate::{read_server::read_server, user_input::user_input};
use std::io::Write;
use std::net::TcpStream;

pub fn group_invite(stream: &mut TcpStream) -> Result<String, String> {
    let mut player_name = String::new();
    let mut check = String::new();
    loop {
        loop {
            println!("Who do you want to invite to your group ?");
            user_input(&mut player_name);
            print!("Are you sure ? [y/n] ");
            user_input(&mut check);
            match check.as_str() {
                "y" | "yes" | "" => break,
                _ => continue,
            }
        }
        if stream
            .write_all(format!("GROUP INVITE Test {player_name}\n").as_bytes())
            .is_err()
        {
            return Err("Lost connection with the server".to_string());
        }
        // TODO: Ask Anna to remove group name from command, server should check the player group
        // automatically
        let result: String = read_server(stream)?;
        if result.is_empty() {
            return Err("Lost connection with the server".to_string());
        }
        if result.starts_with("ERR 401") {
            println!("ERROR: You can't invite someone, you don't belong to any group!");
            continue;
        } else if result.starts_with("ERR 402") {
            println!("ERROR: You can't invite {player_name}, they're already in a group!");
            continue;
        } else if result.starts_with("ERR 202") {
            println!("ERROR: This player doesn't exists. Try another player!");
            continue;
        }
        return Ok(format!("You invited {player_name} to your group").to_string());
    }
}
