use crate::queue::*;
use std::io::{BufReader, prelude::*};
use std::net::TcpStream;
use std::sync::Arc;

pub fn read_server(stream: &TcpStream) -> Result<String, String> {
    let mut buf = BufReader::new(stream.try_clone().unwrap());
    let mut response = String::new();

    match buf.read_line(&mut response) {
        Ok(0) | Err(_) => Err("Lost connection with the server\n".to_string()),
        Ok(_) => Ok(response),
    }
}

pub fn special_check_queue(queue: Arc<ResponseQueue>) -> Result<String, String> {
    let status = queue.status.lock().unwrap();
    Ok(status.clone().to_string())
}

pub fn check_queue(queue: Arc<ResponseQueue>) -> Result<String, String> {
    let mut q = queue.queue.lock().unwrap();
    if q.is_empty() {
        return Err("".to_string());
    }
    let result = q.pop_front().ok_or("No response".to_string());
    // println!("{result:?}");
    result
}
pub fn read_queue(queue: Arc<ResponseQueue>) -> Result<String, String> {
    let mut q = queue.queue.lock().unwrap();
    while q.is_empty() {
        q = queue
            .available
            .wait(q)
            .map_err(|_| "Mutex poisened".to_string())?;
    }
    q.pop_front().ok_or("No response".to_string())
}
