mod commands;
mod events;
pub mod input;
mod queue;
mod read_server;
mod user_input;
use crate::commands::*;
use crate::events::events;
pub use crate::input::input_thread;
use crate::queue::*;
use std::collections::VecDeque;
use std::net::TcpStream;
use std::process::exit;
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
    commands_queue: Arc<ResponseQueue>,
) -> Result<String, String> {
    println!();
    // let commands = Arc::clone(&commands_queue);
    let mut target_npc = String::from("");
    let mut help_dic = create_help();
    loop {
        print!("\u{1b}[6;97m> \u{1b}[0m");
        let mut string = String::new();
        user_input::user_input(&mut string);
        let result = match string.trim() {
            "look" => look(stream, Arc::clone(&commands_queue)),
            "chat" => chat(stream, Arc::clone(&commands_queue)),
            "move" => change_room(stream, Arc::clone(&commands_queue)),
            "quit" => quit(stream, Arc::clone(&commands_queue)),
            "who" => who(stream, Arc::clone(&commands_queue)),
            "group create" => group_create(stream, Arc::clone(&commands_queue)),
            "group invite" => group_invite(stream, Arc::clone(&commands_queue)),
            "group join" => group_join(stream, Arc::clone(&commands_queue)),
            "group leave" => group_leave(stream, Arc::clone(&commands_queue)),
            "group" => dispatcher(stream, Arc::clone(&commands_queue)),
            "take" => take(stream, Arc::clone(&commands_queue)),
            "inventory" => inventory(stream, Arc::clone(&commands_queue)),
            "drop" => drop(stream, Arc::clone(&commands_queue)),
            "talk" => talk(stream, Arc::clone(&commands_queue)),
            "attack" => attack(stream, &mut target_npc, Arc::clone(&commands_queue)),
            "defend" => defend(stream, &target_npc, Arc::clone(&commands_queue)),
            "flee" => flee(stream, &target_npc, Arc::clone(&commands_queue)),
            "status" => status(stream, Arc::clone(&commands_queue)),
            "quest" => quest(stream, Arc::clone(&commands_queue)),
            "quests" => list_quests(stream, Arc::clone(&commands_queue)),
            "help" => help(&mut help_dic),
            "clear" => clear(),
            _ => Ok("Wrong command".to_string()),
        };
        match result {
            Ok(message) => {
                if string.trim() == "quit" {
                    return Ok(message);
                }
                if !message.trim().is_empty() {
                    println!("{}", message.trim());
                }
            }
            Err(message) => {
                return Ok(message);
            }
        }
    }
}

fn main() {
    let mut stream = match connect() {
        Some(tcp_stream) => tcp_stream,
        None => exit(1),
    };
    println!("Welcome to `Un Touriste à Marseille`, an online multiplayer game.");
    match login(&mut stream) {
        Err(message) => {
            println!("{message}");
            exit(1);
        }
        Ok(message) => print!("{message}"),
    }
    let commands_queue = Arc::new(ResponseQueue {
        queue: Mutex::new(VecDeque::new()),
        available: Condvar::new(),
    });
    let event_queue = Arc::new(ResponseQueue {
        queue: Mutex::new(VecDeque::new()),
        available: Condvar::new(),
    });
    let new = stream.try_clone();
    if let Ok(mut streamv2) = new {
        let com_queue = Arc::clone(&commands_queue);
        let ev_queue = Arc::clone(&event_queue);
        let queue = thread::spawn(move || queue_manager(&mut streamv2, com_queue, ev_queue));
        let events = thread::spawn(move || events(event_queue));
        let exit = match_command(&mut stream, commands_queue);
        let (_qr, _er) = (queue.join(), events.join());
        println!("{}", exit.unwrap());
    };
}
