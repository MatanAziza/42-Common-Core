use crate::read_server::read_server;
use std::io::Write;
use std::net::TcpStream;

pub fn who(stream: &mut TcpStream) -> Result<String, String> {
    if stream.write_all("WHO\n".as_bytes()).is_err() {
        return Err("Lost connection with the server".to_string());
    }
    let result: String = read_server(stream)?;
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    let (_ok, info) = result.split_once('=').unwrap();
    Ok(format!("Current players connected to the server: {info}").to_string())
}
