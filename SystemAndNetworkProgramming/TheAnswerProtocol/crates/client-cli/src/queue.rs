use crate::read_server::read_server;
use std::collections::VecDeque;
use std::net::TcpStream;
use std::sync::{Arc, Condvar, Mutex};

pub struct ResponseQueue {
    pub queue: Mutex<VecDeque<String>>,
    pub available: Condvar,
}

pub fn queue_manager(stream: &mut TcpStream, queue: Arc<ResponseQueue>) {
    loop {
        let result: String = read_server(stream).unwrap();
        let mut commands_queue = queue.queue.lock().unwrap();
        commands_queue.push_back(result);
        queue.available.notify_one();
    }
}
