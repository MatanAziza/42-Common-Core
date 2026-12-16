mod commands;
mod events;
pub mod inputs;
mod queue;
mod read_server;
mod user_input;
use crate::commands::*;
use crate::events::events;
pub use crate::inputs::input_thread;
use crate::queue::*;
use crate::user_input::*;
use std::collections::VecDeque;
use std::net::TcpStream;
use std::process::exit;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::sync::mpsc::channel;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

// TODO : GENAI CODE MATCH COMMAND

// fn best_match(input: &str) -> Option<(&'static str, f64)> {
//     COMMANDS
//         .iter()
//         .map(|command| (*command, jaro_winkler(input, command)))
//         .max_by(|a, b| a.1.total_cmp(&b.1))
// }
//
// fn resolve_command(input: &str) -> Option<&'static str> {
//     if COMMANDS.contains(&input) {
//         return Some(input);
//     }
//
//     let (candidate, score) = best_match(input)?;
//
//     if score >= 0.90 {
//         return Some(candidate);
//     }
//
//     if score >= 0.70 {
//         print!(
//             "Unknown command `{input}`. Did you mean `{candidate}`? [y/N] "
//         );
//         io::stdout().flush().ok();
//
//         let mut answer = String::new();
//         io::stdin().read_line(&mu:qt answer).ok();
//
//         i    f answer.trim().eq_ignore_ascii_case("y") {
//             return Some(candidate);
//         }
//     }
//
//     None
// }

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

fn match_command(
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
                    return Ok(message);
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
        input_th.join().unwrap();
    };
}
