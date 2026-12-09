use serde_json::Value;

pub enum Success {
    Connect { id_player: String },
    Look { id_player: String, data: Value },
    Move { id_player: String, new_room: String },
    Quit { id_player: String },
    Chat { id_player: String },
    Who { id_player: String, players: u16 },
    GroupCreate { id_player: String, name: String },
    GroupInvite { id_player: String },
    GroupJoin { id_player: String, name: String },
    GroupLeave { id_player: String },
    Take { id_player: String, item: String },
    Drop { id_player: String, item: String },
    Inventory { id_player: String, data: Value }, // JSON array
    Talk { id_player: String, msg: String },
    Attack { id_player: String, data: Value },
    Defend { id_player: String, data: Value },
    Flee { id_player: String, data: Value },
    // UseItem {id_player:String, item: String}
    Status { id_player: String, data: Value },
    Quest { id_player: String, data: Value },
    // ABANDON_QUEST
    // COMPLETE_QUEST
    Quests { id_player: String, data: Value },
    // Help,
    // ROOMS
    // ITEMS
}

impl Success {
    fn get_id_player(&self) -> String {
        match self {
            Success::Connect { id_player }
            | Success::Look { id_player, .. }
            | Success::Move { id_player, .. }
            | Success::Quit { id_player }
            | Success::Chat { id_player }
            | Success::Who { id_player, .. }
            | Success::GroupCreate { id_player, .. }
            | Success::GroupInvite { id_player }
            | Success::GroupJoin { id_player, .. }
            | Success::GroupLeave { id_player }
            | Success::Take { id_player, .. }
            | Success::Drop { id_player, .. }
            | Success::Inventory { id_player, .. }
            | Success::Talk { id_player, .. }
            | Success::Attack { id_player, .. }
            | Success::Defend { id_player, .. }
            | Success::Flee { id_player, .. }
            | Success::Status { id_player, .. }
            | Success::Quest { id_player, .. }
            | Success::Quests { id_player, .. } => id_player.clone(),
        }
    }

    pub fn to_protocol(&self) -> Result<(String, String), serde_json::Error> {
        let arg: String = match self {
            Success::Connect { .. } => "hello proto=1".to_string(),

            Success::Quit { .. } => "bye".to_string(),

            Success::Chat { .. } | Success::GroupInvite { .. } | Success::GroupLeave { .. } => {
                String::new()
            }

            Success::Look { data, .. }
            | Success::Inventory { data, .. }
            | Success::Attack { data, .. }
            | Success::Defend { data, .. }
            | Success::Flee { data, .. }
            | Success::Status { data, .. }
            | Success::Quest { data, .. }
            | Success::Quests { data, .. } => serde_json::to_string(&data)?,

            Success::Move { new_room, .. } => format!("room={}", new_room),

            Success::Who { players, .. } => format!("players={}", players),

            Success::GroupCreate { name, .. } | Success::GroupJoin { name, .. } => {
                format!("group={}", name)
            }

            Success::Take { item, .. } => format!("taken={}", item),

            Success::Drop { item, .. } => format!("dropped={}", item),

            Success::Talk { msg, .. } => msg.to_string(),
        };

        let message = if arg.is_empty() {
            "OK\n".to_string()
        } else {
            format!("OK {}\n", arg)
        };

        Ok((Success::get_id_player(self), message))
    }
}

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn you_can_success_to_string() {
//         todo!();
//     }
// }
