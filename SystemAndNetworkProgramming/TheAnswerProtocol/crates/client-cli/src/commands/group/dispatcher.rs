use crate::user_input::user_input;
use crate::*;
use std::net::TcpStream;

pub fn dispatcher(stream: &mut TcpStream) -> Result<String, String> {
    let mut group_type = String::new();
    loop {
        println!("Which group command do you want to do ?\n- create\n- invite\n- join\n- leave");
        user_input(&mut group_type);
        match group_type.as_str() {
            "create" => return group_create(stream),
            "invite" => return group_invite(stream),
            "join" => return group_join(stream),
            "leave" => return group_leave(stream),
            _ => {
                println!("Wrong command. Try again!");
                continue;
            }
        };
    }
}
