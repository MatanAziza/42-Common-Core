use crate::commands::*;

pub fn attack(
    stream: &mut TcpStream,
    target_npc: &mut String,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut npc_name = String::new();
    push_status("Attack".to_string(), print_queue.clone());
    if target_npc.is_empty() {
        push_print(
            "Who do you want to attack?\n".to_string(),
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
        target_npc.push_str(npc_name.as_str());
    } else {
        npc_name.push_str(target_npc);
    }
    push_status("Fight".to_string(), print_queue.clone());
    if stream
        .write_all(format!("ATTACK {npc_name}\n").as_bytes())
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
            "{Red}[ERROR] There is no such NPC in this room!\r{Reset}\n"
        ));
    } else if result.starts_with("ERR 405") {
        return Ok(format!(
            "{Red}[ERROR] The NPC you want to attack is not hostile!\r{Reset}\n"
        ));
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    let data: HashMap<String, Value> = from_str(info).unwrap();
    let mut string = String::new();
    let hp = data["player_hp"].as_i64().unwrap();
    let color: Colors = if hp > 75 {
        Green
    } else if hp > 30 {
        Yellow
    } else {
        Red
    };
    string.push_str(&format!("Your HP: {color}{hp}{Reset}\r\n"));
    string.push_str(&format!(
        "Damage inflicted this round: {Red}{}{Reset}\r\n",
        data["damage"]
    ));
    let hp = data["npc_hp"].as_i64().unwrap();
    let color: Colors = if hp > 75 {
        Green
    } else if hp > 30 {
        Yellow
    } else {
        Red
    };
    string.push_str(&format!("{npc_name}'s HP: {color}{hp}{Reset}\r\n"));
    string.push_str(&format!(
        "{}'s next turn is '{}'\r\nWhat will you do ? {Red}Attack{Reset} | {Blue}Defend{Reset} | {Yellow}Flee{Reset}\r\n",
        npc_name,
        data["next_turn"].to_string().trim_matches('"')
    ));
    Ok(string)
}
