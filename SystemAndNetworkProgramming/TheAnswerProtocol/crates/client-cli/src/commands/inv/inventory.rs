use crate::commands::*;

use crate::queue_ops::wait_queue;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn inventory(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    if stream.write_all("INVENTORY\n".as_bytes()).is_err() {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = wait_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    //TODO: Ask Anna to replace template with mine
    use serde_json::from_str;
    let data: Vec<String> = from_str(info).unwrap();
    let mut items = String::new();
    for item in &data {
        items.push_str(&format!("\r\n- {item}"));
    }
    if items.is_empty() {
        items.push_str(format!("\r\n{Italic}a fly gets out of your wallet{Reset}\n").as_str());
    }
    Ok(format!("Inventory:{items}\r\n").to_string())
}
