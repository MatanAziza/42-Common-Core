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
    push_status("Group".to_string(), print_queue.clone());
    push_print(
        "Which group command do you want to do ?\r\n- create\r\n- invite\r\n- join\r\n- leave\n"
            .to_string(),
        print_queue.clone(),
    );
    user_input(&mut group_type, Arc::clone(&input_queue));
    match group_type.as_str() {
        "create" => group_create(stream, queue, input_queue, print_queue),
        "invite" => group_invite(stream, queue, input_queue, print_queue),
        "join" => group_join(stream, queue, input_queue, print_queue),
        "leave" => group_leave(stream, queue, input_queue, print_queue),
        _ => Ok("Wrong command. Try again!\n".to_string()),
    }
}
