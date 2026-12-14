use crate::queue::*;

use crate::read_server::*;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn quit(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    if stream.write_all("QUIT\n".as_bytes()).is_err() {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    Ok("See you next time !\n".to_string())
}
