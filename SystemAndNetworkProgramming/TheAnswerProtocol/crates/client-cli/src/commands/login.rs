use crate::commands::*;

fn check_username(name: &mut String, print_queue: Arc<ResponseQueue>) -> Result<(), ()> {
    if name.contains(" ") {
        push_print(
            format!("{Red}[ERROR] Your username can't contain spaces{Reset}\n"),
            print_queue.clone(),
        );
        name.clear();
        return Err(());
    } else if name.is_empty() {
        push_print(
            format!("{Red}[ERROR] You can't use an empty username!{Reset}\n"),
            print_queue.clone(),
        );
        name.clear();
        return Err(());
    } else if name.len() > 20 {
        push_print(
            format!("{Red}[ERROR] You can't use a username longer than 20 characters!{Reset}\n"),
            print_queue,
        );
        name.clear();
        return Err(());
    }
    Ok(())
}

pub fn login(
    stream: &mut TcpStream,
    talkie: &mut Sender<String>,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut s = String::new();
    push_status("Login".to_string(), print_queue.clone());
    push_print(
        "Welcome to `Un Touriste à Marseille`, an online multiplayer game.\n".to_string(),
        print_queue.clone(),
    );
    loop {
        push_print(
            "Please type `connect` to start playing!\n".to_string(),
            print_queue.clone(),
        );
        user_input(&mut s, Arc::clone(&input_queue));
        if s == "quit\r" {
            return Err("See you next time !\n".to_string());
        }
        if s.trim() != "connect" {
            push_print(
                format!(
                    "{Red}[ERROR] You can't type any other command while you're not connected{Reset}\n"
                ),
                print_queue.clone(),
            );
            s.clear();
            continue;
        }
        break;
    }
    let mut name = String::new();
    loop {
        push_print(
            "What username will you use ?\n".to_string(),
            print_queue.clone(),
        );
        user_input(&mut name, Arc::clone(&input_queue));
        if name == "quit\r" {
            return Err("See you next time !\n".to_string());
        }
        if let Err(()) = check_username(&mut name, print_queue.clone()) {
            continue;
        }
        if stream
            .write_all(format!("CONNECT {name}\r\n").as_bytes())
            .is_err()
        {
            return Err("Lost connection with the server\n".to_string());
        }
        talkie.send("Go".to_string()).unwrap();
        let result = wait_queue(queue.clone()).unwrap();
        if result.starts_with("ERR 201") {
            push_print(
                format!("{Red}[ERROR] Someone is already using that username.{Reset}\n"),
                print_queue.clone(),
            );
            name.clear();
            continue;
        }
        return Ok("You successfully connected to the server. Enjoy your quest!\n".to_string());
    }
}
