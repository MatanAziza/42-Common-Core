use crate::commands::*;

pub fn take(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut item_name = String::new();
    push_status("Take".to_string(), print_queue.clone());
    push_print(
        "Which item do you want to pick up?\n".to_string(),
        print_queue.clone(),
    );
    user_input(&mut item_name, Arc::clone(&input_queue));
    if item_name.contains(" ") {
        return Ok("[ERROR] The item name can't contain spaces\n".to_string());
    } else if item_name.is_empty() {
        return Ok("[ERROR] The item name can't be empty\n".to_string());
    }
    if stream
        .write_all(format!("TAKE {item_name}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = wait_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    if result.starts_with("ERR 404") {
        return Ok("[ERROR] This item doesn't exist!\n".to_string());
    }
    let (_ok, info) = result.split_once('=').unwrap();
    Ok(format!("You picked '{}'!\n", info.trim()).to_string())
}
