use std::{
    collections::VecDeque,
    io::BufReader,
    net::TcpStream,
    sync::{
        Arc, Condvar, Mutex,
        mpsc::{Receiver, TryRecvError},
    },
};

use crate::queue_ops::receive_server;

pub struct ResponseQueue {
    pub status: Mutex<String>,
    pub queue: Mutex<VecDeque<String>>,
    pub available: Condvar,
}

pub fn queue_manager(
    stream: &mut TcpStream,
    com_queue: Arc<ResponseQueue>,
    ev_queue: Arc<ResponseQueue>,
    walkie: Receiver<String>,
) {
    let mut connected = false;
    let mut logged = false;
    let mut buf = BufReader::new(stream.try_clone().unwrap());
    loop {
        let radio = match walkie.try_recv() {
            Ok(msg) => msg,
            Err(TryRecvError::Empty) => String::new(),
            Err(TryRecvError::Disconnected) => "Over".to_string(),
        };
        if radio == "Go" {
            connected = true;
        } else if radio == "Over" {
            let mut events_queue = ev_queue.queue.lock().unwrap();
            events_queue.push_back("".to_string());
            ev_queue.available.notify_one();
            let mut commands_queue = com_queue.queue.lock().unwrap();
            commands_queue.push_back("".to_string());
            com_queue.available.notify_one();
            break;
        }
        if connected {
            let result: String = match receive_server(&mut buf) {
                Err(_) => "".to_string(),
                Ok(msg) => msg,
            };
            if result.is_empty() {
                let mut events_queue = ev_queue.queue.lock().unwrap();
                events_queue.push_back("".to_string());
                ev_queue.available.notify_one();
                let mut commands_queue = com_queue.queue.lock().unwrap();
                commands_queue.push_back("".to_string());
                com_queue.available.notify_one();
                break;
            } else if result.starts_with("EVT") && logged {
                let mut events_queue = ev_queue.queue.lock().unwrap();
                events_queue.push_back(result);
                ev_queue.available.notify_one();
            } else {
                if result.as_str() == "OK hello proto=1\n" {
                    logged = true;
                }
                let mut commands_queue = com_queue.queue.lock().unwrap();
                commands_queue.push_back(result);
                com_queue.available.notify_one();
            }
        }
    }
}
