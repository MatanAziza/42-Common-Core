use crate::read_server::read_server;
use crate::user_input::user_input;
use std::io::Write;
use std::net::TcpStream;

pub fn login(stream: &mut TcpStream) -> Result<String, String> {
    let mut s = String::new();
    loop {
        println!("Please type `connect` to start playing!");
        user_input(&mut s);
        if s != "connect" {
            println!("You can't type any other command while you're not connected");
            continue;
        }
        break;
    }
    let mut name = String::new();
    loop {
        println!("What username will you use ?");
        user_input(&mut name);
        if name.is_empty() {
            println!("ERROR: You can't use an empty username!");
            continue;
        }
        // let result = "OK connected";
        if stream
            .write_all(format!("CONNECT {name}\r\n").as_bytes())
            .is_err()
        {
            return Err("Lost connection with the server".to_string());
        }
        let result: String = read_server(stream)?;
        if result.starts_with("ERR 201") {
            println!("ERROR: Someone is already using that username.");
            continue;
        }
        return Ok("You successfully connected to the server. Enjoy your quest!".to_string());
    }
}
