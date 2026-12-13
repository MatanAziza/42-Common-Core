use crate::push_print;
use crate::queue::*;
use crate::read_server::*;
use crate::user_input::user_input;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn change_room(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut raw_dir = String::new();
    push_print(
        "Which direction do you want to move to ?\n".to_string(),
        print_queue.clone(),
    );
    user_input(&mut raw_dir, Arc::clone(&input_queue));
    let dir = match raw_dir.to_lowercase().as_str() {
        "n" | "north" => "North".to_string(),
        "s" | "south" => "South".to_string(),
        "e" | "east" => "East".to_string(),
        "w" | "west" => "West".to_string(),
        _ => {
            push_print(
                "Not a valid direction. Try again!\n".to_string(),
                print_queue.clone(),
            );
            return Ok("".to_string());
        }
    };
    if stream
        .write_all(format!("MOVE {dir}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    if result.starts_with("ERR 301") {
        return Ok("The direction you moved to has no exits. Try again!\n".to_string());
    }
    let (_ok, info) = result.split_once('=').unwrap();
    Ok(format!("You moved into the {}\n", info.trim()).to_string())
}
