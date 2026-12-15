#[derive(Debug)]
pub enum CommandError {
    NameInUse,
    NoExit,
    NotInGroup,
    AlreadyInGroup,
    PlayerNotFound,
    ItemNotFound,
    ItemNotInInventory,
    NpcNotFound,
    NpcNotHostile,
    NoQuestAvailable,
    ConnectionFailed,
    SendFailed,
}

impl CommandError {
    pub fn info(&self) -> (u16, &str) {
        match self {
            CommandError::NameInUse => (201, "NAME_IN_USE"),
            CommandError::NoExit => (301, "NO_EXIT"),
            CommandError::NotInGroup => (401, "NOT_IN_GROUP"),
            CommandError::AlreadyInGroup => (402, "ALREADY_IN_GROUP"),
            CommandError::PlayerNotFound => (404, "PLAYER_NOT_FOUND"),
            CommandError::ItemNotFound => (404, "ITEM_NOT_FOUND"),
            CommandError::ItemNotInInventory => (404, "ITEM_NOT_IN_INVENTORY"),
            CommandError::NpcNotFound => (404, "NPC_NOT_FOUND"),
            CommandError::NpcNotHostile => (405, "NPC_NOT_HOSTILE"),
            CommandError::NoQuestAvailable => (406, "NO_QUEST_AVAILABLE"),
            CommandError::ConnectionFailed => (900, "CONNECTION_FAILED"),
            CommandError::SendFailed => (901, "SEND_FAILED"), 
        }
    }

    pub fn to_protocol(&self) -> String {
        let (id_err, message) = self.info();

        let message = format!("ERR {} {}\n", id_err, message);

        message
    }
}



// pub fn handle_error(error: ServerError) -> Result<String, ServerError> {
//     match error {
//         ServerError::Protocol(err) => Ok(err.to_string()),
//         other => Err(other),
//     }
// } ====== UTILISER DANS DISPATCHER !!!!!!

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn you_can_info() {
//         todo!();
//     }

//     #[test]
//     fn you_can_handle_to_string() {
//         todo!();
//     }

//     #[test]
//     fn you_can_handle_error() {
//         todo!();
//     }
// }