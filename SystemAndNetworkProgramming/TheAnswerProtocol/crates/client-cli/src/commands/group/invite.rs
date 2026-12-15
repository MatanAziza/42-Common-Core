use crate::push_print;
use crate::queue::*;
use crate::read_server::*;
use crate::user_input::push_status;
use crate::user_input::user_input;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn group_invite(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut player_name = String::new();
    let mut check = String::new();
    push_status("Group Invite".to_string(), print_queue.clone());
    push_print(
        "Who do you want to invite to your group ?\n".to_string(),
        print_queue.clone(),
    );
    user_input(&mut player_name, Arc::clone(&input_queue));
    if player_name.is_empty() {
        return Ok("[ERROR] Empty nametag.\n".to_string());
    } else if player_name.contains(" ") {
        return Ok("[ERROR] A player nametag can't contain spaces.\n".to_string());
    }
    push_print("Are you sure ? [y/n] \n".to_string(), print_queue.clone());
    user_input(&mut check, Arc::clone(&input_queue));
    match check.to_lowercase().as_str() {
        "y" | "yes" | "" => {}
        "n" | "no" => return group_invite(stream, queue, input_queue, print_queue),
        _ => {
            return Ok("Unknown command. try again.\n".to_string());
        }
    }
    if stream
        .write_all(format!("GROUP INVITE {player_name}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server\n".to_string());
    }
    // TODO: Ask Anna to remove group name from command, server should check the player group
    // automatically
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    if result.starts_with("ERR 401") {
        return Ok(
            "[ERROR] You can't invite someone, you don't belong to any group!\n".to_string(),
        );
    } else if result.starts_with("ERR 402") {
        return Ok(
            "[ERROR] You can't invite {player_name}, they're already in a group!\n".to_string(),
        );
    } else if result.starts_with("ERR 404") {
        return Ok("[ERROR] This player doesn't exists. Try another player!\n".to_string());
    }
    Ok(format!("You invited {player_name} to your group\n").to_string())
}
