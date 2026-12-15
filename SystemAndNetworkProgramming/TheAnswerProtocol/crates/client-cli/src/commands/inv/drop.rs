use crate::push_status;
use crate::queue::*;
use crate::read_server::*;
use crate::user_input::push_print;
use crate::user_input::user_input;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn drop(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut item_name = String::new();
    push_status("Drop".to_string(), print_queue.clone());
    push_print(
        "Which item do you want to drop?\n".to_string(),
        print_queue.clone(),
    );
    user_input(&mut item_name, Arc::clone(&input_queue));
    if item_name.contains(" ") {
        return Ok("[ERROR] The item name can't contain spaces\n".to_string());
    } else if item_name.is_empty() {
        return Ok("[ERROR] The item name can't be empty\n".to_string());
    }
    if stream
        .write_all(format!("DROP {item_name}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    if result.starts_with("ERR 404") {
        return Ok(format!(
            "[ERROR] You don't have {item_name} in your inventory!\n"
        ));
    }
    let (_ok, info) = result.split_once('=').unwrap();
    Ok(format!("You dropped '{}'!\n", info.trim()).to_string())
}
