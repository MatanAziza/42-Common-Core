use crate::{queue::ResponseQueue, read_server::read_queue};
use std::sync::Arc;

pub fn user_input(string: &mut String, input_queue: Arc<ResponseQueue>) {
    let result = read_queue(input_queue).unwrap();
    string.push_str(result.as_str());
}

pub fn push_status(status: String, print_queue: Arc<ResponseQueue>) {
    let mut stat = print_queue.status.lock().unwrap();
    stat.clear();
    stat.push_str(status.as_str());
    print_queue.available.notify_one();
}
pub fn push_print(string: String, print_queue: Arc<ResponseQueue>) {
    let mut pr_queue = print_queue.queue.lock().unwrap();
    pr_queue.push_back(string);
    print_queue.available.notify_one();
}
