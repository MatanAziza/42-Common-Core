use crate::push_print;
use crate::queue::*;
use crate::read_server::*;
use crate::user_input::user_input;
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
    loop {
        push_print(
            "How do you want to name your group ?\n".to_string(),
            print_queue.clone(),
        );
        user_input(&mut group_name, Arc::clone(&input_queue));
        if group_name.is_empty() {
            return Ok("Error: Empty name.\n".to_string());
        }
        push_print("Are you sure ? [y/n] ".to_string(), print_queue.clone());
        user_input(&mut check, Arc::clone(&input_queue));
        match check.to_lowercase().as_str() {
            "y" | "yes" | "" => break,
            "n" | "no" => return Ok("".to_string()),
            _ => {
                push_print(
                    "Unknown command. try again.\n".to_string(),
                    print_queue.clone(),
                );
                continue;
            }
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
            "ERROR: {group_name} already exists. Try another name!\n"
        ));
    } else if result.starts_with("ERR 402") {
        return Ok("ERROR: You already are in a group!\n".to_string());
    }
    let (_ok, info) = result.split_once('=').unwrap();
    Ok(format!("You created {}!\n", info.trim()).to_string())
}
