use crate::commands::*;

pub fn status(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    if stream.write_all("STATUS\n".as_bytes()).is_err() {
        return Err("Lost connection with the server\n".to_string());
    }
    let result = wait_queue(queue).unwrap();
    if result.is_empty() {
        return Err("Lost connection with the server\n".to_string());
    }
    let (_ok, info) = result.split_once(' ').unwrap();
    use serde_json::from_str;
    let data: HashMap<String, Value> = from_str(info).unwrap();
    let mut string = String::new();
    string.push_str(&format!("hp: {}\r\n", data["hp"]));
    string.push_str(&format!("max_hp: {}\r\n", data["max_hp"]));
    string.push_str(&format!("status: {}\r\n", data["status"]));
    Ok(string)
}
