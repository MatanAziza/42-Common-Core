use crate::commands::*;

use crate::{
    queue_ops::{push_print, push_status, wait_queue},
    threads::ResponseQueue,
    user_input::user_input,
};

pub fn change_room(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut raw_dir = String::new();
    push_status("Move".to_string(), print_queue.clone());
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
            return Ok(format!(
                "{Red}[ERROR] Not a valid direction. Try again!{Reset}\n"
            ));
        }
    };
    if stream
        .write_all(format!("MOVE {dir}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = wait_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    if result.starts_with("ERR 301") {
        return Ok(format!(
            "{Red}[ERROR] The direction you moved to has no exits. Try again!{Reset}\n"
        ));
    }
    let (_ok, info) = result.split_once('=').unwrap();
    Ok(format!("You moved into the {}\n", info.trim()).to_string())
}
