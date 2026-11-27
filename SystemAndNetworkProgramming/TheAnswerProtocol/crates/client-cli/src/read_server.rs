use std::io::{BufReader, prelude::*};
use std::net::TcpStream;

pub fn read_server(stream: &TcpStream) -> Result<String, String> {
    let mut buf = BufReader::new(stream.try_clone().unwrap());
    let mut response = String::new();

    match buf.read_line(&mut response) {
        Ok(0) | Err(_) => Err("Lost connection with the server".to_string()),
        Ok(_) => Ok(response),
    }
}
