use crate::queue::*;

use crate::read_server::*;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn who(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    if stream.write_all("WHO\n".as_bytes()).is_err() {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    let (_ok, info) = result.split_once('=').unwrap();
    Ok(format!("Current players connected to the server: {}\n", info.trim()).to_string())
}
