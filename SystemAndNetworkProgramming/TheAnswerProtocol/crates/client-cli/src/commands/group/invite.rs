use crate::{read_server::read_server, user_input::user_input};
use std::io::Write;
use std::net::TcpStream;

pub fn group_invite(stream: &mut TcpStream) -> Result<String, String> {
    let mut player_name = String::new();
    let mut check = String::new();
    loop {
        println!("Who do you want to invite to your group ?");
        user_input(&mut player_name);
        print!("Are you sure ? [y/n] ");
        user_input(&mut check);
        match check.to_lowercase().as_str() {
            "y" | "yes" | "" => break,
            "n" | "no" => return Ok("".to_string()),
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
        return Ok("ERROR: You can't invite someone, you don't belong to any group!".to_string());
    } else if result.starts_with("ERR 402") {
        return Ok(
            "ERROR: You can't invite {player_name}, they're already in a group!".to_string(),
        );
    } else if result.starts_with("ERR 202") {
        return Ok("ERROR: This player doesn't exists. Try another player!".to_string());
    }
    Ok(format!("You invited {player_name} to your group").to_string())
}
