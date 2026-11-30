mod commands;
mod read_server;
mod user_input;
use crate::commands::*;
// use std::io::{Write, stdin, stdout};
use std::net::TcpStream;
use std::process::exit;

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

fn match_command(stream: &mut TcpStream) -> Result<String, String> {
    println!();
    loop {
        print!("\u{1b}[6;97m> \u{1b}[0m");
        let mut string = String::new();
        user_input::user_input(&mut string);
        let result = match string.trim() {
            "look" => look(stream),
            "move" => change_room(stream),
            "quit" => quit(stream),
            "who" => who(stream),
            "group create" => group_create(stream),
            "group invite" => group_invite(stream),
            "group join" => group_join(stream),
            "group leave" => group_leave(stream),
            "group" => dispatcher(stream),
            "take" => take(stream),
            "inventory" => inventory(stream),
            "drop" => drop(stream),
            "talk" => talk(stream),
            "attack" => attack(stream),
            "status" => status(stream),
            "quest" => quest(stream),
            "quests" => list_quests(stream),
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
                return Err(message);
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
    let exit = match_command(&mut stream);
    println!("{}", exit.unwrap());
}
