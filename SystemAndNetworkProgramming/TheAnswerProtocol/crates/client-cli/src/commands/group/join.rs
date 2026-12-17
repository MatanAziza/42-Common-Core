use crate::commands::*;

pub fn group_join(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut group_name = String::new();
    let mut check = String::new();
    push_status("Group Join".to_string(), print_queue.clone());
    push_print(
        "Which group do jou want to join?\n".to_string(),
        print_queue.clone(),
    );
    user_input(&mut group_name, Arc::clone(&input_queue));
    if group_name.is_empty() {
        return Ok(format!("{Red}[ERROR] Empty group name.{Reset}\n"));
    } else if group_name.contains(" ") {
        return Ok(format!(
            "{Red}[ERROR] A group name can't contain spaces.{Reset}\n"
        ));
    }
    push_print("Are you sure ? [y/n] \n".to_string(), print_queue.clone());
    user_input(&mut check, Arc::clone(&input_queue));
    match check.to_lowercase().as_str() {
        "y" | "yes" | "" => {}
        "n" | "no" => return group_join(stream, queue, input_queue, print_queue),
        _ => {
            return Ok(format!("{Red}[ERROR] Unknown command. try again.{Reset}\n"));
        }
    }
    if stream
        .write_all(format!("GROUP JOIN {group_name}\n").as_bytes())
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
            "{Red}[ERROR] You can't join this group, it doesn't exist!{Reset}\n"
        ));
    } else if result.starts_with("ERR 402") {
        return Ok(format!(
            "{Red}[ERROR] You can't join this group, you already are in one!{Reset}\n"
        ));
    }
    let (_ok, info) = result.split_once('=').unwrap();
    Ok(format!("You joined {}!\n", info.trim()).to_string())
}
