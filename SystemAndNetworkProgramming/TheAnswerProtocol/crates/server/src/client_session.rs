use std::net::IpAddr;
use std::sync::{
    Arc, Mutex,
    mpsc::{Receiver, RecvError, SendError, Sender, channel},
};
// use std::collections::VecDeque;
// use serde_json::Result;
use crate::logging_manager::LoggingManager;
use game::player::Player;
use tracing::Span;

pub struct ClientSession {
    id: u64,
    address_ip: IpAddr,
    disconnect: Mutex<bool>,
    nb_command: Mutex<u64>,
    // last_heartbeat: Instant,
    span: Span,
    player: Mutex<Option<Arc<Player>>>,
    receiver: Mutex<Receiver<String>>,
    sender: Sender<String>,
}

impl ClientSession {
    pub fn new(id: u64, address_ip: IpAddr) -> Self {
        let (tx, rx) = channel::<String>();
        ClientSession {
            id: id,
            address_ip: address_ip,
            disconnect: Mutex::new(false),
            nb_command: Mutex::new(0),
            span: LoggingManager::create_client_span(address_ip),
            player: Mutex::new(None),
            receiver: Mutex::new(rx),
            sender: tx,
            // send_queue: Mutex::new(VecDeque::new()),
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn address_ip(&self) -> IpAddr {
        self.address_ip
    }

    pub fn is_disconnecting(&self) -> bool {
        *self.disconnect.lock().unwrap()
    }

    pub fn request_disconnect(&self) {
        *self.disconnect.lock().unwrap() = true;
    }

    pub fn span(&self) -> Span {
        self.span.clone()
    }

    pub fn is_authenticated(&self) -> bool {
        self.player.lock().unwrap().is_some()
    }

    pub fn add_player(&self, player: Player) {
        *self.player.lock().unwrap() = Some(Arc::new(player));
    }

    pub fn player(&self) -> Option<Arc<Player>> {
        self.player.lock().unwrap().clone()
    }

    pub fn get_player_name(&self) -> String {
        self.player
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .character
            .name
            .clone()
    }

    pub fn get_player_id(&self) -> String {
        self.player
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .character
            .id
            .clone()
    }

    pub fn get_player_room(&self) -> String {
        self.player
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .character
            .room_id
            .clone()
    }
    //TODO: Comments/uncomment but group not treated
    // pub fn get_player_group(&self) -> String {
    // 	self.player.lock().unwrap().as_ref().unwrap().character.group_id.clone()
    // }

    pub fn command_count(&self) -> u64 {
        *self.nb_command.lock().unwrap()
    }

    pub fn increment_command_count(&self) {
        *self.nb_command.lock().unwrap() += 1;
    }

    pub fn enqueue_message(&self, message: String) -> Result<(), SendError<String>> {
        self.sender.send(message)
    }

    pub fn stop_writer(&self) -> Result<(), SendError<String>> {
        self.sender.send("STOP\n".to_string())
    }

    pub fn take_message(&self) -> Result<String, RecvError> {
        self.receiver.lock().unwrap().recv()
    }
}

