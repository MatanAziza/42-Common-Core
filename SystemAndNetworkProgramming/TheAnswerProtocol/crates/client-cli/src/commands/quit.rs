use crate::push_print;
use crate::push_status;
use crate::queue::*;
use crate::read_server::*;
use crate::user_input;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn forced_quit(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    push_status("Quit".to_string(), print_queue.clone());
    if stream.write_all("QUIT\n".as_bytes()).is_err() {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    Ok("See you next time !\n".to_string())
}
pub fn quit(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut check = String::new();
    push_status("Quit".to_string(), print_queue.clone());
    push_print("Are you sure ? [y/n] \n".to_string(), print_queue.clone());
    user_input(&mut check, Arc::clone(&input_queue));
    match check.to_lowercase().as_str() {
        "y" | "yes" | "" => {}
        "n" | "no" => return Ok("".to_string()),
        _ => return Ok("Unknown command. try again.\n".to_string()),
    }
    if stream.write_all("QUIT\n".as_bytes()).is_err() {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    Ok("See you next time !\n".to_string())
}
