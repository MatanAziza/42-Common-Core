use crate::{queue_ops::wait_queue, threads::ResponseQueue};
use std::sync::Arc;

pub fn user_input(string: &mut String, input_queue: Arc<ResponseQueue>) {
    let result = wait_queue(input_queue).unwrap();
    string.push_str(result.as_str());
}
