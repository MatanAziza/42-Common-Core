use crate::queue::*;
use crate::user_input::user_input;
use crate::*;
use std::net::TcpStream;
use std::sync::Arc;

pub fn dispatcher(
    stream: &mut TcpStream,
    queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut group_type = String::new();
    loop {
        println!(
            "Which group command do you want to do ?\r\n- create\r\n- invite\r\n- join\r\n- leave\n"
        );
        user_input(&mut group_type, Arc::clone(&input_queue));
        match group_type.as_str() {
            "create" => return group_create(stream, queue, input_queue, print_queue),
            "invite" => return group_invite(stream, queue, input_queue, print_queue),
            "join" => return group_join(stream, queue, input_queue, print_queue),
            "leave" => return group_leave(stream, queue, input_queue, print_queue),
            _ => {
                push_print(
                    "Wrong command. Try again!\n".to_string(),
                    print_queue.clone(),
                );
                continue;
            }
        };
    }
}
