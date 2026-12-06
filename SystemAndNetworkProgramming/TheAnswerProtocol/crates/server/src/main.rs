mod logging_manager;
mod network_manager;
mod client_manager;
mod client_session;
mod command_dispatcher;
mod server;
mod error;

use crate::server::Server;

fn main() {
    let mut server = match Server::new("127.0.0.1:8080".to_string()){
        Ok(server) => server,
        Err(err) => {
            eprintln!("Failed to initialize server: {}", err);
            return;
        }
    };

    server.run();
}
