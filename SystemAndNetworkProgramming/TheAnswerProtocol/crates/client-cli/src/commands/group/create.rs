use crate::queue::*;
use crate::read_server::*;
use crate::user_input::user_input;
use crate::{push_print, push_status};
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn group_create(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut group_name = String::new();
    let mut check = String::new();
    push_status("Group Create".to_string(), print_queue.clone());
    push_print(
        "How do you want to name your group ?\n".to_string(),
        print_queue.clone(),
    );
    user_input(&mut group_name, Arc::clone(&input_queue));
    if group_name.is_empty() {
        return Ok("[ERROR] Your group name can't be empty.\n".to_string());
    } else if group_name.contains(" ") {
        return Ok("[ERROR] Your group name cant contain spaces.\n".to_string());
    }
    push_print("Are you sure ? [y/n] \n".to_string(), print_queue.clone());
    user_input(&mut check, Arc::clone(&input_queue));
    match check.to_lowercase().as_str() {
        "y" | "yes" | "" => {}
        "n" | "no" => return group_create(stream, queue, input_queue, print_queue),
        _ => {
            return Ok("Unknown command. try again.\n".to_string());
        }
    }
    if stream
        .write_all(format!("GROUP CREATE {group_name}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    if result.starts_with("ERR 201") {
        return Ok(format!(
            "[ERROR] {group_name} already exists. Try another name!\n"
        ));
    } else if result.starts_with("ERR 402") {
        return Ok("[ERROR] You already are in a group!\n".to_string());
    }
    let (_ok, info) = result.split_once('=').unwrap();
    Ok(format!("You created {}!\n", info.trim()).to_string())
}
