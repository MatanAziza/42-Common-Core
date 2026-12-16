use std::{
    io::{BufRead, BufReader},
    net::TcpStream,
    sync::Arc,
};

use crate::threads::ResponseQueue;

pub fn receive_server(buf: &mut BufReader<TcpStream>) -> Result<String, String> {
    let mut response = String::new();

    match buf.read_line(&mut response) {
        Ok(0) | Err(_) => Err("Lost connection with the server\n".to_string()),
        Ok(_) => Ok(response),
    }
}

pub fn check_status(queue: Arc<ResponseQueue>) -> Result<String, String> {
    let status = queue.status.lock().unwrap();
    Ok(status.clone().to_string())
}

pub fn push_status(status: String, print_queue: Arc<ResponseQueue>) {
    let mut stat = print_queue.status.lock().unwrap();
    stat.clear();
    stat.push_str(status.as_str());
    print_queue.available.notify_one();
}

pub fn check_queue(queue: Arc<ResponseQueue>) -> Result<String, String> {
    let mut q = queue.queue.lock().unwrap();
    if q.is_empty() {
        return Err("".to_string());
    }
    let result = q.pop_front().ok_or("No response".to_string());
    // println!("{result:?}");
    result
}
pub fn wait_queue(queue: Arc<ResponseQueue>) -> Result<String, String> {
    let mut q = queue.queue.lock().unwrap();
    while q.is_empty() {
        q = queue
            .available
            .wait(q)
            .map_err(|_| "Mutex poisened".to_string())?;
    }
    q.pop_front().ok_or("No response".to_string())
}

pub fn push_print(string: String, print_queue: Arc<ResponseQueue>) {
    let mut pr_queue = print_queue.queue.lock().unwrap();
    pr_queue.push_back(string);
    print_queue.available.notify_one();
}
