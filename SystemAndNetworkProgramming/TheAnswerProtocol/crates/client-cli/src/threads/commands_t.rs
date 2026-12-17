use std::{
    net::TcpStream,
    sync::{Arc, mpsc::Sender},
};

use crate::commands::*;
use crate::push_print;
use crate::push_status;
use crate::threads::ResponseQueue;
use crate::user_input::user_input;

pub fn match_command(
    stream: &mut TcpStream,
    talkie: &mut Sender<String>,
    commands_queue: Arc<ResponseQueue>,
    input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    let mut target_npc = String::from("");
    let mut help_dic = create_help();
    match login(
        stream,
        talkie,
        commands_queue.clone(),
        Arc::clone(&input_queue),
        print_queue.clone(),
    ) {
        Err(message) => {
            // push_print(message.clone(), print_queue.clone());
            return Ok(message);
        }
        Ok(message) => {
            push_print(message, print_queue.clone());
        }
    }
    push_status("".to_string(), print_queue.clone());
    loop {
        let mut string = String::new();
        user_input(&mut string, Arc::clone(&input_queue));
        let result = match string.as_str() {
            "look" => look(stream, Arc::clone(&commands_queue)),
            "chat" => chat(
                stream,
                Arc::clone(&commands_queue),
                Arc::clone(&input_queue),
                print_queue.clone(),
            ),
            "move" => change_room(
                stream,
                Arc::clone(&commands_queue),
                Arc::clone(&input_queue),
                print_queue.clone(),
            ),
            "quit" => quit(
                stream,
                Arc::clone(&commands_queue),
                input_queue.clone(),
                print_queue.clone(),
            ),
            "quit\r" => forced_quit(stream, Arc::clone(&commands_queue), print_queue.clone()),
            "who" => who(stream, Arc::clone(&commands_queue)),
            "group create" => group_create(
                stream,
                Arc::clone(&commands_queue),
                Arc::clone(&input_queue),
                print_queue.clone(),
            ),
            "group invite" => group_invite(
                stream,
                Arc::clone(&commands_queue),
                Arc::clone(&input_queue),
                print_queue.clone(),
            ),
            "group join" => group_join(
                stream,
                Arc::clone(&commands_queue),
                Arc::clone(&input_queue),
                print_queue.clone(),
            ),
            "group leave" => group_leave(
                stream,
                Arc::clone(&commands_queue),
                Arc::clone(&input_queue),
                print_queue.clone(),
            ),
            "group" => dispatcher(
                stream,
                Arc::clone(&commands_queue),
                Arc::clone(&input_queue),
                print_queue.clone(),
            ),
            "take" => take(
                stream,
                Arc::clone(&commands_queue),
                Arc::clone(&input_queue),
                print_queue.clone(),
            ),
            "inventory" => inventory(stream, Arc::clone(&commands_queue)),
            "drop" => drop(
                stream,
                Arc::clone(&commands_queue),
                Arc::clone(&input_queue),
                print_queue.clone(),
            ),
            "talk" => talk(
                stream,
                Arc::clone(&commands_queue),
                Arc::clone(&input_queue),
                print_queue.clone(),
            ),
            "attack" => attack(
                stream,
                &mut target_npc,
                Arc::clone(&commands_queue),
                Arc::clone(&input_queue),
                print_queue.clone(),
            ),
            "defend" => defend(stream, &target_npc, Arc::clone(&commands_queue)),
            "flee" => flee(stream, &target_npc, Arc::clone(&commands_queue)),
            "status" => status(stream, Arc::clone(&commands_queue)),
            "quest" => quest(
                stream,
                Arc::clone(&commands_queue),
                Arc::clone(&input_queue),
                print_queue.clone(),
            ),
            "quests" => list_quests(stream, Arc::clone(&commands_queue)),
            "help" => help(&mut help_dic),
            "clear" => clear(),
            _ => Ok("Wrong command\n".to_string()),
        };
        push_status("".to_string(), print_queue.clone());
        match result {
            Ok(message) => {
                if string.trim() == "quit" {
                    match message.is_empty() {
                        true => {}
                        false => return Ok(message),
                    }
                }
                if !message.trim().is_empty() {
                    push_print(message, Arc::clone(&print_queue));
                }
            }
            Err(message) => {
                return Ok(message);
            }
        }
    }
}
