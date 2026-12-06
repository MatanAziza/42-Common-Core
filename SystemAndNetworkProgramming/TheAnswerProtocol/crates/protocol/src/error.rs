#[derive(Debug)]
pub enum CommandError {
    NameInUse {id_player: String},
    NoExit {id_player: String},
    NotInGroup {id_player: String},
    AlreadyInGroup {id_player: String},
    PlayerNotFound {id_player: String},
    ItemNotFound {id_player: String},
    ItemNotInInventory {id_player: String},
    NpcNotFound {id_player: String},
    NpcNotHostile {id_player: String},
    NoQuestAvailable {id_player: String},
    ConnectionFailed {id_player: String},
    SendFailed {id_player: String},
}

impl CommandError {
    pub fn info(&self) -> (&str, u16, &str) {
        match self {
            CommandError::NameInUse {id_player} => (id_player, 201, "NAME_IN_USE"),
            CommandError::NoExit {id_player} => (id_player, 301, "NO_EXIT"),
            CommandError::NotInGroup {id_player} => (id_player, 401, "NOT_IN_GROUP"),
            CommandError::AlreadyInGroup {id_player} => (id_player, 402, "ALREADY_IN_GROUP"),
            CommandError::PlayerNotFound {id_player} => (id_player, 404, "PLAYER_NOT_FOUND"),
            CommandError::ItemNotFound {id_player} => (id_player, 404, "ITEM_NOT_FOUND"),
            CommandError::ItemNotInInventory {id_player} => (id_player, 404, "ITEM_NOT_IN_INVENTORY"),
            CommandError::NpcNotFound {id_player} => (id_player, 404, "NPC_NOT_FOUND"),
            CommandError::NpcNotHostile {id_player} => (id_player, 405, "NPC_NOT_HOSTILE"),
            CommandError::NoQuestAvailable {id_player} => (id_player, 406, "NO_QUEST_AVAILABLE"),
            CommandError::ConnectionFailed {id_player} => (id_player, 900, "CONNECTION_FAILED"),
            CommandError::SendFailed {id_player} => (id_player, 901, "SEND_FAILED"), 
        }
    }

    pub fn to_protocol(&self) -> (String, String) {
        let (id_player, id_err, message) = self.info();

        let message = format!("ERR {} {}\n", id_err, message);

        (id_player.to_string(), message)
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