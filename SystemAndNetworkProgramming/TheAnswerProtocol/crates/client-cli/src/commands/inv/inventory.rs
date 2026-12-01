use crate::queue::*;

use crate::read_server::*;
use std::io::Write;
use std::net::TcpStream;
use std::sync::Arc;

pub fn inventory(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    if stream.write_all("INVENTORY\n".as_bytes()).is_err() {
        return Err("Lost connection with the server".to_string());
    }
    let result = read_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server".to_string());
    }
    // let (_ok, info) = result.split_once(' ').unwrap();
    let info = r#"["item.herbs", "item.loaf_bread"]"#;
    // let info = r#"[]"#;
    //TODO: Ask Anna to replace template with mine
    use serde_json::from_str;
    let data: Vec<String> = from_str(info).unwrap();
    let mut items = String::new();
    for item in &data {
        items.push_str(&format!("\n- {item}"));
    }
    if items.is_empty() {
        items.push_str("\n\u{1b}[3;97ma fly gets out of your wallet\u{1b}[0;97m");
    }
    Ok(format!("Inventory:{items}").to_string())
}
