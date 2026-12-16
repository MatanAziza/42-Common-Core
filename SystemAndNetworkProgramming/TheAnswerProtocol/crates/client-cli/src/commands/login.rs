use crate::push_status;
use crate::queue::ResponseQueue;
use crate::read_server::*;
use crate::user_input::{push_print, user_input};
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;
use std::sync::mpsc::Sender;

fn check_username(name: &mut String, print_queue: Arc<ResponseQueue>) -> Result<(), ()> {
    if name.contains(" ") {
        push_print(
            "[ERROR] Your username can't contain spaces\n".to_string(),
            print_queue.clone(),
        );
        name.clear();
        return Err(());
    } else if name.is_empty() {
        push_print(
            "[ERROR] You can't use an empty username!\n".to_string(),
            print_queue.clone(),
        );
        name.clear();
        return Err(());
    } else if name.len() > 20 {
        push_print(
            "[ERROR] You can't use a username longer than 20 characters!\n".to_string(),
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
                "You can't type any other command while you're not connected\n".to_string(),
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
        talkie.send("Go".to_string());
        let result = read_queue(queue.clone()).unwrap();
        if result.starts_with("ERR 201") {
            push_print(
                "[ERROR] Someone is already using that username.\n".to_string(),
                print_queue.clone(),
            );
            name.clear();
            continue;
        }
        return Ok("You successfully connected to the server. Enjoy your quest!\n".to_string());
    }
}
