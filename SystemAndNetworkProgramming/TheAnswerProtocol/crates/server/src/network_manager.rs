use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread::{self, Builder, JoinHandle};
use std::time::Duration;
use tracing;

use protocol::parser::parse_packet;

use crate::client_manager::ClientManager;
use crate::client_session::ClientSession;
use crate::command_dispatcher::CommandDispatcher;
use crate::error::ServerError;

pub struct NetworkManager {
    address: String,
    shutdown: Arc<Mutex<bool>>,
    listener: TcpListener,
    threads: Mutex<Vec<JoinHandle<Result<(), ServerError>>>>,
}

impl NetworkManager {
    pub fn new(address: String, shutdown: Arc<Mutex<bool>>) -> Result<Self, ServerError> {
        let listener = TcpListener::bind(&address).map_err(ServerError::Network)?;

        listener
            .set_nonblocking(true)
            .map_err(ServerError::Network)?;

        let threads = Mutex::new(Vec::new());

        tracing::info!("TCP server listening on {}", address);

        Ok(NetworkManager {
            address,
            shutdown,
            listener,
            threads,
        })
    }

    fn add_thread(&self, handle: JoinHandle<Result<(), ServerError>>) {
        self.threads.lock().unwrap().push(handle);
    }

    pub fn join_threads(&self) {
        let mut threads = self.threads.lock().unwrap();

        for handle in threads.drain(..) {
            match handle.join() {
                Ok(Ok(())) => {}
                Ok(Err(err)) => {
                    tracing::error!("Client session ended with error: {:?}", err);
                }
                Err(_) => {
                    tracing::error!("Client handler thread panicked");
                }
            }
        }
    }

    fn is_shutdowning(&self) -> bool {
        *self.shutdown.lock().unwrap()
    }

    pub fn run_tcp_socket(
        &self,
        client_manager: Arc<ClientManager>,
        command_dispatcher: Arc<CommandDispatcher>,
    ) -> Result<(), ServerError> {
        let mut result = Ok(());

        loop {
            if self.is_shutdowning() {
                break;
            }

            match self.listener.accept() {
                Ok((stream, _address)) => {
                    tracing::info!("New client connection accepted");

                    let clients = Arc::clone(&client_manager);
                    let dispatcher = Arc::clone(&command_dispatcher);

                    match Builder::new()
                        .spawn(move || Self::run_client_session(stream, clients, dispatcher))
                    {
                        Ok(handle) => {
                            self.add_thread(handle);
                            tracing::info!("Client handler thread spawned successfully");
                        }
                        Err(e) => {
                            tracing::warn!(
                                error = %e,
                                "Failed to spawn client handler thread. Connection will be dropped"
                            );
                        }
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(50));
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {
                    tracing::warn!(
                        error = %e,
                        "Accept interrupted, retrying"
                    );
                    continue;
                }
                Err(e) if e.kind() == ErrorKind::ConnectionAborted => {
                    tracing::warn!(
                        error = %e,
                        "Incoming connection aborted"
                    );
                    continue;
                }
                Err(e) => {
                    tracing::error!(
                        error = %e,
                        "Unrecoverable error while accepting connection"
                    );
                    result = Err(ServerError::Network(e));
                    break;
                }
            }
        }

        tracing::info!("TCP server stopped");

        result
    }

    fn run_client_session(
        stream: TcpStream,
        client_manager: Arc<ClientManager>,
        command_dispatcher: Arc<CommandDispatcher>,
    ) -> Result<(), ServerError> {
        let address = stream.peer_addr().map_err(ServerError::Network)?;

        stream
            .set_read_timeout(Some(Duration::from_millis(500)))
            .map_err(ServerError::Network)?;

        let client = match client_manager.add_client(address.ip()) {
            Some(client) => client,
            None => return Ok(()),
        };

        let span = client.span();
        let _guard = span.enter();

        tracing::info!("Client connected");

        let result = NetworkManager::handle_client(
            stream,
            Arc::clone(&client),
            Arc::clone(&command_dispatcher),
        );

        client_manager.remove_client(client.id());

        match &result {
            Ok(()) => {
                tracing::info!("Client disconnected normally");
            }
            Err(ServerError::InvalidCommand) => {
                tracing::warn!("Client disconnected: invalid command");
            }
            Err(ServerError::LineTooLong) => {
                tracing::warn!("Client disconnected: line too long");
            }
            Err(ServerError::IncompleteLine) => {
                tracing::warn!("Client disconnected: incomplete line");
            }
            Err(ServerError::ThreadSpawn(e)) => {
                tracing::error!(
                    error = %e,
                    "Failed to spawn client writer thread");
            }
            Err(err) => {
                tracing::error!("Client session ended with error: {:?}", err);
            }
        }

        result
    }

    fn handle_client(
        stream: TcpStream,
        client: Arc<ClientSession>,
        command_dispatcher: Arc<CommandDispatcher>,
    ) -> Result<(), ServerError> {
        let mut writer = stream.try_clone().map_err(ServerError::Network)?;

        let mut reader = BufReader::new(stream);

        let writer_client = Arc::clone(&client);

        let writer_handle = Builder::new()
            .spawn(move || Self::send_response(&mut writer, writer_client))
            .map_err(ServerError::ThreadSpawn)?;

        tracing::info!("Client writer thread spawned successfully");

        let mut result = Ok(());
        let mut receive_buffer = Vec::new();

        loop {
            let packet = match NetworkManager::process_data(&mut reader, &mut receive_buffer, 1024)
            {
                Ok(Some(packet)) => packet,
                Ok(None) => {
                    tracing::info!("Client disconnected");
                    break;
                }
                Err(ServerError::ReadTimeout) => {
                    if client.is_disconnecting() {
                        tracing::info!("Client disconnection requested");
                        break;
                    }
                    continue;
                }
                Err(err) => {
                    result = Err(err);
                    break;
                }
            };

            // log la command - a revoir
            // tracing::info!(
            //     "Receive packet",
            //     packet: &packet,
            // );

            // client.increment_command_count();

            match parse_packet(packet) {
                Some(command) => {
                    if let Err(err) =
                        command_dispatcher.dispatch_command(command, Arc::clone(&client))
                    {
                        print!("ERROR!!!!");
                        result = Err(err);
                        break;
                    }
                    // on log ok
                }
                None => {
                    result = Err(ServerError::InvalidCommand);
                    break;
                }
            }
        }

        let stop_result = client.stop_writer().map_err(ServerError::ChannelSend);
        let writer_result = writer_handle.join().map_err(|_| ServerError::ThreadPanic);

        result?;
        stop_result?;
        writer_result?;

        Ok(())
    }

    fn process_data(
        reader: &mut BufReader<TcpStream>,
        buf: &mut Vec<u8>,
        max_bytes: u64,
    ) -> Result<Option<String>, ServerError> {
        if buf.len() as u64 >= max_bytes {
            return Err(ServerError::LineTooLong);
        }

        let remaining_bytes = max_bytes - buf.len() as u64;

        let read = match reader.by_ref().take(remaining_bytes).read_until(b'\n', buf) {
            Ok(read) => read,
            Err(e) if e.kind() == ErrorKind::WouldBlock || e.kind() == ErrorKind::TimedOut => {
                return Err(ServerError::ReadTimeout);
            }
            Err(e) => return Err(ServerError::Network(e)),
        };

        // no bytes read
        if read as u64 == 0 {
            return if buf.is_empty() {
                Ok(None)
            } else {
                Err(ServerError::IncompleteLine)
            };
        }

        // line too long
        if buf.len() as u64 == max_bytes && buf.last() != Some(&b'\n') {
            return Err(ServerError::LineTooLong);
        }

        // incomplete line
        if buf.last() != Some(&b'\n') {
            return Err(ServerError::ReadTimeout);
        }

        let packet = std::mem::take(buf);

        String::from_utf8(packet)
            .map(Some)
            .map_err(ServerError::InvalidUTF8)
    }

    fn send_response(
        writer: &mut TcpStream,
        client: Arc<ClientSession>,
    ) -> Result<(), ServerError> {
        loop {
            match client.take_message() {
                Ok(message) => {
                    if message == "STOP\n" {
                        tracing::info!("Writer thread stopping");
                        return Ok(());
                    }
                    let mut packet = message.into_bytes();
                    if packet.last() != Some(&b'\n') {
                        packet.push(b'\n');
                    }

                    writer.write_all(&packet).map_err(ServerError::Network)?;
                }
                Err(_) => return Ok(()),
            }
        }
    }
}
