use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use tracing;
// use tracing_subscriber::registry;

use crate::client_session::ClientSession;

struct ClientRegistery {
    clients: HashMap<u64, Arc<ClientSession>>,
    nb_clients: u64,
    next_id: u64,
}

pub struct ClientManager {
    client_registery: Mutex<ClientRegistery>,
    shutdown: Arc<Mutex<bool>>,
}

impl ClientManager {
    pub fn new(shutdown: Arc<Mutex<bool>>) -> Self {
        ClientManager {
            client_registery: Mutex::new(ClientRegistery {
                clients: HashMap::new(),
                nb_clients: 0,
                next_id: 0,
            }),
            shutdown,
        }
    }

    pub fn next_id(&self) -> u64 {
        let registery = self.client_registery.lock().unwrap();

        registery.next_id
    }

    pub fn nb_clients(&self) -> u64 {
        let registery = self.client_registery.lock().unwrap();

        registery.nb_clients
    }

    pub fn add_client(&self, address: IpAddr) -> Option<Arc<ClientSession>> {
        let shutdown = self.shutdown.lock().unwrap();

        if *shutdown {
            return None;
        }

        let mut registery = self.client_registery.lock().unwrap();

        let id = registery.next_id;
        let client = Arc::new(ClientSession::new(id, address));

        registery.clients.insert(id, Arc::clone(&client));
        registery.nb_clients += 1;
        registery.next_id += 1;

        tracing::info!("Client added to ClientManager");

        Some(client)
    }

    pub fn remove_client(&self, id: u64) {
        let mut registery = self.client_registery.lock().unwrap();

        if registery.clients.remove(&id).is_some() {
            registery.nb_clients -= 1;
            tracing::info!("Client removed from ClientManager");
        }
    }

    pub fn remove_all(&self) {
        let mut registery = self.client_registery.lock().unwrap();

        registery.clients.clear();
        registery.nb_clients = 0;
    }

    pub fn get_client(&self, player_id: String) -> Option<Arc<ClientSession>> {
        let registery = self.client_registery.lock().unwrap();

        for client in registery.clients.values() {
            if let Some(player) = client.player() {
                if player.character.id == player_id {
                    return Some(Arc::clone(client));
                }
            }
        }

        None
    }

    pub fn get_all_clients(&self) -> Vec<Arc<ClientSession>> {
        let registery = self.client_registery.lock().unwrap();

        registery.clients.values().cloned().collect()
    }

    pub fn get_clients_by_room(&self, room_id: &str) -> Vec<Arc<ClientSession>> {
        let registery = self.client_registery.lock().unwrap();

        registery
            .clients
            .values()
            // .filter(|client| client.get_player_room() == room_id)
            .filter(|client| true)
            .cloned()
            .collect()
    }

    //TODO: Comments/uncomment but group not treated
    // pub fn get_clients_by_group(&self, group_id: &str) -> Vec<Arc<ClientSession>> {
    // 	let registery = self.client_registery.lock().unwrap();
    //
    // 	registery.clients.values()
    // 		.filter(|client| client.get_player_group() == group_id)
    // 		.cloned()
    // 		.collect()
    // }

    // verifier le flooding command
    // limitation des connection venant d'une meme address ip

    // suivi des thread tout les 5 minutes

    // etat de la connection

    // decinnection des clients
}
