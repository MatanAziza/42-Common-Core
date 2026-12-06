use std::{
    fmt,
    io,
    string::FromUtf8Error,
    sync::mpsc::{RecvError, SendError},
};
use serde_json::Error as JsonError;

use protocol::error::CommandError;

#[derive(Debug)]
pub enum ServerError {
    Serialization(JsonError),
    Protocol (CommandError),
    Network(io::Error),
    ReadTimeout,
    ChannelSend(SendError<String>),
    ChannelReceiver(RecvError),
    ThreadSpawn(io::Error),
    ThreadPanic,
    Tracing(String),
    LineTooLong,
    IncompleteLine,
    InvalidUTF8(FromUtf8Error),
    InvalidCommand,
    // et d'autre qu'on sait pas encore 
}

impl fmt::Display for ServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServerError::Serialization(err) => write!(f, "Serialization error: {}", err),
            ServerError::Protocol(_) => write!(f, "Protocol error"),
            ServerError::Network(err) => write!(f, "Network error: {}", err),
            ServerError::ReadTimeout => write!(f, "Read timeout"),
            ServerError::ChannelSend(err) => write!(f, "Channel send error: {}", err),
            ServerError::ChannelReceiver(err) => write!(f, "Channel receiver error: {}", err),
            ServerError::ThreadSpawn(err) => write!(f, "Thread spawn error: {}", err),
            ServerError::ThreadPanic => write!(f, "Thread panic"),
            ServerError::Tracing(err) => write!(f, "Tracing error: {}", err),
            ServerError::LineTooLong => write!(f, "Line too long"),
            ServerError::IncompleteLine => write!(f, "Incomplete line"),
            ServerError::InvalidUTF8(err) => write!(f, "Invalid UTF-8: {}", err),
            ServerError::InvalidCommand => write!(f, "Invalid command"),
        }
    }
}

impl std::error::Error for ServerError {}