use crate::read_server::read_server;
use std::collections::VecDeque;
use std::net::TcpStream;
use std::sync::{Arc, Condvar, Mutex};

pub struct ResponseQueue {
    pub status: Mutex<String>,
    pub queue: Mutex<VecDeque<String>>,
    pub available: Condvar,
}

pub fn queue_manager(
    stream: &mut TcpStream,
    com_queue: Arc<ResponseQueue>,
    ev_queue: Arc<ResponseQueue>,
) {
    let mut connected = false;
    loop {
        let result: String = match read_server(stream) {
            Err(_) => "".to_string(),
            Ok(msg) => msg,
        };
        // println!("{result:?}, connected:{connected}");
        if result.is_empty() {
            let mut events_queue = ev_queue.queue.lock().unwrap();
            events_queue.push_back("".to_string());
            ev_queue.available.notify_one();
            let mut commands_queue = com_queue.queue.lock().unwrap();
            commands_queue.push_back("".to_string());
            com_queue.available.notify_one();
            break;
        } else if result.starts_with("EVT") && connected {
            let mut events_queue = ev_queue.queue.lock().unwrap();
            events_queue.push_back(result);
            ev_queue.available.notify_one();
        } else {
            if result.as_str() == "OK hello proto=1\n" {
                connected = true;
            }
            let mut commands_queue = com_queue.queue.lock().unwrap();
            commands_queue.push_back(result);
            com_queue.available.notify_one();
        }
    }
}
