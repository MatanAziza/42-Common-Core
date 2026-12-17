use crate::commands::*;

pub fn talk(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut npc_name = String::new();
    push_status("Talk".to_string(), print_queue.clone());
    push_print(
        "Who do you want to talk to?\n".to_string(),
        print_queue.clone(),
    );
    user_input(&mut npc_name, Arc::clone(&input_queue));
    if npc_name.contains(" ") {
        return Ok(format!(
            "{Red}[ERROR] The NPC name can't contain spaces{Reset}\n"
        ));
    } else if npc_name.is_empty() {
        return Ok(format!("{Red}[ERROR] The NPC name can't be empty{Reset}\n"));
    }
    if stream
        .write_all(format!("TALK {npc_name}\n").as_bytes())
        .is_err()
    {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = wait_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    if result.starts_with("ERR 404") {
        return Ok(format!(
            "{Red}[ERROR] There is no such NPC in this room!{Reset}\n"
        ));
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    Ok(format!("{}: {}\n", npc_name, info.trim()).to_string())
}
