use crate::read_server::read_server;
use std::io::Write;
use std::net::TcpStream;

pub fn quit(stream: &mut TcpStream) -> Result<String, String> {
    if stream.write_all("QUIT\n".as_bytes()).is_err() {
        return Err("Lost connection with the server".to_string());
    }
    let result: String = read_server(stream)?;
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    Ok("See you next time !".to_string())
}
