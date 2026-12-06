use std::sync::{Arc, Mutex};
use tracing;

use crate::error::ServerError;
use crate::network_manager::NetworkManager;
use crate::logging_manager::LoggingManager;
use crate::client_manager::ClientManager;
use crate::command_dispatcher::CommandDispatcher;

pub struct Server {
	shutdown: Arc<Mutex<bool>>,
	logging: LoggingManager,
	network: NetworkManager,
	clients: Arc<ClientManager>,
	dispatcher: Arc<CommandDispatcher>,
}

impl Server {
	pub fn new(address: String) -> Result<Self, ServerError> {
		let shutdown = Arc::new(Mutex::new(false));
		let logging = LoggingManager::new()?;
		tracing::info!("Logging system initialized successfully");
	
		let network = NetworkManager::new(address, Arc::clone(&shutdown))?;
		tracing::info!("Network manager initialized successfully");

		let clients = Arc::new(ClientManager::new(Arc::clone(&shutdown)));
		tracing::info!("Client manager initialized successfully");

		let dispatcher = Arc::new(CommandDispatcher::new(Arc::clone(&clients)));
		tracing::info!("Command dispatcher initialized successfully");
	
		tracing::info!("Server initialized successfully");

		Ok(Server{
			shutdown,
			logging,
			network, // chargement du game world
			clients,
			dispatcher,
		})
	}

	pub fn run(&mut self) {
		// creation du thread shutdownd si on a envie
		if let Err(err) = self.network.run_tcp_socket(Arc::clone(&self.clients), Arc::clone(&self.dispatcher)) {
			tracing::error!(
				error = %err,
				"bla bla"
			);
			self.request_shutdown();
			self.active_shutdown();

		}
	}

	fn request_shutdown(&mut self) {
		*self.shutdown.lock().unwrap() = true;
	}

	fn active_shutdown(&mut self) {
		for client in self.clients.get_all_clients() {
            client.request_disconnect();
        }

        self.network.join_threads();
	}
}