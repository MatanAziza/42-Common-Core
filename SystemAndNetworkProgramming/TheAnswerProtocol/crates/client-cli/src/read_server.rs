use crate::queue::*;
use std::io::{BufReader, prelude::*};
use std::net::TcpStream;
use std::sync::Arc;

pub fn read_server(stream: &TcpStream) -> Result<String, String> {
    let mut buf = BufReader::new(stream.try_clone().unwrap());
    let mut response = String::new();

    match buf.read_line(&mut response) {
        Ok(0) | Err(_) => Err("Lost connection with the server".to_string()),
        Ok(_) => Ok(response),
    }
}

pub fn read_queue(queue: Arc<ResponseQueue>) -> Result<String, String> {
    let mut commands_queue = queue.queue.lock().unwrap();
    // let result = read_queue(queue).unwrap();
    while commands_queue.is_empty() {
        commands_queue = queue
            .available
            .wait(commands_queue)
            .map_err(|_| "Mutex poisened".to_string())?;
    }
    commands_queue.pop_front().ok_or("No response".to_string())
}
