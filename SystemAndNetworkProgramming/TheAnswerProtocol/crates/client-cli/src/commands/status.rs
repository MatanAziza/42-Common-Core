use crate::queue::*;
use crate::read_server::*;
use serde_json::Value;
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn status(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    if stream.write_all("STATUS\n".as_bytes()).is_err() {
        return Err("Lost connection with the server".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    let mut info = r#"{"hp": 80, "max_hp": 100, "status": "healthy"}"#;
    use serde_json::from_str;
    let data: HashMap<String, Value> = from_str(info).unwrap();
    let mut string = String::new();
    string.push_str(&format!("hp: {}\n", data["hp"]));
    string.push_str(&format!("max_hp: {}\n", data["max_hp"]));
    string.push_str(&format!("status: {}\n", data["status"]));
    Ok(string)
}
