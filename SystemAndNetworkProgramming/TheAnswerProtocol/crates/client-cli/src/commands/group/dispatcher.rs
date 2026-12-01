use crate::queue::*;
use crate::user_input::user_input;
use crate::*;
use std::net::TcpStream;
use std::sync::Arc;

pub fn dispatcher(stream: &mut TcpStream, queue: Arc<ResponseQueue>) -> Result<String, String> {
    let mut group_type = String::new();
    loop {
        println!("Which group command do you want to do ?\n- create\n- invite\n- join\n- leave");
        user_input(&mut group_type);
        match group_type.as_str() {
            "create" => return group_create(stream, queue),
            "invite" => return group_invite(stream, queue),
            "join" => return group_join(stream, queue),
            "leave" => return group_leave(stream, queue),
            _ => {
                println!("Wrong command. Try again!");
                continue;
            }
        };
    }
}
