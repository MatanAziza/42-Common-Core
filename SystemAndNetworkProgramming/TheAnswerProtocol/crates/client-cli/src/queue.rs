use crate::read_server::read_server;
use std::collections::VecDeque;
use std::net::TcpStream;
use std::sync::{Arc, Condvar, Mutex};

pub struct ResponseQueue {
    pub queue: Mutex<VecDeque<String>>,
    pub available: Condvar,
}

pub fn queue_manager(
    stream: &mut TcpStream,
    com_queue: Arc<ResponseQueue>,
    ev_queue: Arc<ResponseQueue>,
) {
    loop {
        let mut stop = false;
        let result: String = match read_server(stream) {
            Err(_) => {
                stop = true;
                "".to_string()
            }
            Ok(msg) => msg,
        };
        if result.starts_with("EVT") {
            let mut events_queue = ev_queue.queue.lock().unwrap();
            events_queue.push_back(result);
            ev_queue.available.notify_one();
        } else {
            let mut commands_queue = com_queue.queue.lock().unwrap();
            commands_queue.push_back(result);
            com_queue.available.notify_one();
        }
        if stop {
            break;
        }
    }
}
