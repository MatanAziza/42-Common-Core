use crate::queue::ResponseQueue;
use crate::read_server::*;
use crate::user_input::{push_print, user_input};
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn login(
    stream: &mut TcpStream,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut s = String::new();
    loop {
        push_print(
            "Please type `connect` to start playing!\n".to_string(),
            print_queue.clone(),
        );
        user_input(&mut s, Arc::clone(&input_queue));
        if s != "connect" {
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
        if name.is_empty() {
            push_print(
                "ERROR: You can't use an empty username!\n".to_string(),
                print_queue.clone(),
            );
            continue;
        }
        if name.len() > 20 {
            push_print(
                "ERROR: You can't use a username longer than 20 characters!\n".to_string(),
                print_queue.clone(),
            );
            continue;
        }
        if stream
            .write_all(format!("CONNECT {name}\r\n").as_bytes())
            .is_err()
        {
            return Err("Lost connection with the server\n".to_string());
        }
        let result = read_server(stream).unwrap();
        if result.starts_with("ERR 201") {
            push_print(
                "ERROR: Someone is already using that username.\n".to_string(),
                print_queue.clone(),
            );
            continue;
        }
        return Ok("You successfully connected to the server. Enjoy your quest!\n".to_string());
    }
}
