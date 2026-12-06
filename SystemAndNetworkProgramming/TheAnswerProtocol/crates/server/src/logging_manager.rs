use std::io::{self, Write};
use std::net::IpAddr;
use tracing;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{fmt, EnvFilter};
use crate::error::ServerError;

struct SplitWriter {
	stdout: io::Stdout,
	stderr: io::Stderr,
}

impl Write for SplitWriter {
	fn write(&mut self, buf:&[u8]) -> io::Result<usize> {
		let log_str = String::from_utf8_lossy(buf);

		if log_str.contains("\"level\":\"ERROR\"") {
			self.stderr.write_all(buf)?;
		} else {
			self.stdout.write_all(buf)?;
		}

		Ok(buf.len())
	}

	fn flush(&mut self) -> io::Result<()> {
		self.stdout.flush()?;
		self.stderr.flush()
	}
}
pub struct LoggingManager {
	_guard: WorkerGuard,
}

impl LoggingManager {
	pub fn new() -> Result<Self, ServerError> {
		let split_writer = SplitWriter {
			stdout: io::stdout(),
			stderr: io::stderr(),
		};

		let (non_blocking, guard) = tracing_appender::non_blocking(split_writer);

		fmt()
			.json()
			.with_writer(non_blocking)
			.with_env_filter(EnvFilter::from_default_env())
			.try_init()
			.map_err(|e| ServerError::Tracing(e.to_string()))?;

		Ok(LoggingManager{
			_guard: guard,
		})
	}

	pub fn create_client_span(client_ip: IpAddr)-> tracing::Span {
		tracing::info_span!(
			"tcp_connection",
			client_ip = %client_ip,
			client_name = tracing::field::Empty,
		)
	}
}

// dans le cas de warn ou d'error , repete des info importantes pour le filtrage !!!!!!!!!!!!!!! 
// creer des span enfant pour authentification et disconnect et command processing et quest et combat ...
//Span::enter() et Span::in_scope()

// pub fn log_disconnection(span: &Span) {
// 	// mettre un status pour differentier les deconnection demamder (info) et les deconncetion (error ou warn?) a l'arrache 
// 	info!(
// 		parent: &span,
// 		"connection "
// 	)
// 	// creation d'un json de disconncet
// 	// creation d'un event info
// }

// // log authentification -> a voir si ca sert a creer le span 
// pub fn log_authentification_success(client_ip: IpAddr, span: &Span, name: String) {
// 	span.record("client_name", name);


// }

// pub fn log_authentification_failure() {

// }



// // monitor abuse patters :
// 	// command flooding
// 	// rapid conncetion 

// // command received from client with player name and parameters
// pub fn log_client_command(){

// }

// // all server response success/error sent to client 
// pub fn log_server_response() {
// 	// c'est des warn en cas d'erreur protocole
// 	// sinon c'est des infos
// }

// // worls state change :
// 	// item movements
// pub fn log_item_movement() {

// }
// 	// NCP intercations
// pub fn log_client_request_ncp() {

// }
// pub fn log_ncp_response() {

// }
// 	// combat reseults 
// pub fn log_combat() {
// 	// action, status client/ncp after action 
// 	// qui fait laction => attaquant
// 	// sur qui => adversaire
// 	// quel action
// 	// status de l'attaquant apres action 
// 	// status de l'adversaire apres action 
// }

// // quest progress and completion events
// pub fn log_quest() {
// 	// quel player
// 	// quel quest 
// 	// quel action 
// 	// quel resultat a l'action 
// 	// si ca complete la quest
// }

// // EST CE QUE JE NE FERAIS PAS UN SEULE FONCTION QUI PRENDS EN PARAMETRE IP, NAME, SPAN, MESSAGE A METTRE, DATA?


