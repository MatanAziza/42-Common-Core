mod colors;
mod commands;
mod queue_ops;
mod threads;
mod user_input;
pub mod utils;
pub use utils::Capitalize;
// use crate::commands::*;
use crate::queue_ops::*;
use crate::threads::*;
use std::collections::VecDeque;
use std::net::TcpStream;
use std::process::exit;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::sync::mpsc::channel;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

fn connect() -> Option<std::net::TcpStream> {
    println!("Try to connect to server ...");
    match TcpStream::connect("127.0.0.1:8080") {
        Ok(stream) => {
            println!("Success !");
            Some(stream)
        }
        Err(e) => {
            eprintln!("Failed to establish connection: {}", e);
            None
        }
    }
}

fn init_queues() -> [Arc<ResponseQueue>; 4] {
    let input_queue = Arc::new(ResponseQueue {
        status: Mutex::new(String::new()),
        queue: Mutex::new(VecDeque::new()),
        available: Condvar::new(),
    });
    let print_queue = Arc::new(ResponseQueue {
        status: Mutex::new(String::new()),
        queue: Mutex::new(VecDeque::new()),
        available: Condvar::new(),
    });
    let commands_queue = Arc::new(ResponseQueue {
        status: Mutex::new(String::new()),
        queue: Mutex::new(VecDeque::new()),
        available: Condvar::new(),
    });
    let event_queue = Arc::new(ResponseQueue {
        status: Mutex::new(String::new()),
        queue: Mutex::new(VecDeque::new()),
        available: Condvar::new(),
    });
    [input_queue, print_queue, commands_queue, event_queue]
}

fn main() {
    let stream = match connect() {
        Some(tcp_stream) => tcp_stream,
        None => exit(1),
    };
    let recx = stream.try_clone();
    let sendx = stream.try_clone();
    let (mut talkie, walkie): (Sender<String>, Receiver<String>) = channel();
    if let Ok(mut receiver) = recx
        && let Ok(mut sender) = sendx
    {
        let [input_queue, print_queue, commands_queue, event_queue] = init_queues();
        let in_queue = input_queue.clone();
        let pr_queue = print_queue.clone();
        let input_th = thread::spawn(move || input_thread(in_queue, pr_queue));
        let com_queue = Arc::clone(&commands_queue);
        let ev_queue = Arc::clone(&event_queue);
        let pr_queue = print_queue.clone();
        let queue_th = thread::spawn(move || {
            queue_manager(&mut receiver, com_queue.clone(), ev_queue.clone(), walkie)
        });
        let events_th = thread::spawn(move || events(event_queue.clone(), pr_queue.clone()));
        let exit = match_command(
            &mut sender,
            &mut talkie,
            commands_queue,
            input_queue,
            Arc::clone(&print_queue),
        );
        talkie.send("Over".to_string()).unwrap();
        push_print(exit.unwrap(), Arc::clone(&print_queue));
        queue_th.join().unwrap();
        events_th.join().unwrap();
        let _ = input_th.join().unwrap();
    };
}
