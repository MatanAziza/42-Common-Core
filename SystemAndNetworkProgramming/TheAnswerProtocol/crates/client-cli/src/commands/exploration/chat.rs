use crate::commands::*;

pub fn chat(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut scope = String::new();
    push_status("Chat".to_string(), print_queue.clone());
    push_print(
        "Where do you want to send your message (Global/Room/Group)?\n".to_string(),
        print_queue.clone(),
    );
    user_input(&mut scope, Arc::clone(&input_queue));
    scope = scope.to_uppercase();
    let mut message: String = match scope.as_str() {
        "GLOBAL" | "ROOM" | "GROUP" => String::new(),
        _ => return Ok(format!("{Red}[ERROR] Wrong scope format.{Reset}\n")),
    };
    push_status(format!("{} Chat", scope.capitalize()), print_queue.clone());
    push_print("What's your message ?\n".to_string(), print_queue.clone());
    user_input(&mut message, Arc::clone(&input_queue));
    if message.len() > 128 {
        return Ok(format!("{Red}[ERROR] Message too long.{Reset}\n"));
    }
    if message.is_empty() {
        return Ok(format!("{Red}[ERROR] Empty message.{Reset}\n"));
    }
    if stream
        .write_all(format!("CHAT {scope} {message}\r\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = wait_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    Ok("\n".to_string())
}
