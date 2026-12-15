use serde_json::Value;

pub enum Success {
    Connect,
    Look {data: Value},
    Move {new_room: String},
    Quit,
    Chat,
    Who {players: u16},
    GroupCreate {name: String},
    GroupInvite,
    GroupJoin {name: String},
    GroupLeave,
    Take {item: String},
    Drop {item: String},
    Inventory {data: Value}, // JSON array
    Talk {msg: String},
    Attack {data: Value},
    Defend {data: Value},
	Flee {data: Value},
	// UseItem {item: String}
    Status {data: Value},
    Quest {data: Value},
    // ABANDON_QUEST
    // COMPLETE_QUEST
    Quests {data: Value},
    // Help,
    // ROOMS
    // ITEMS
}

impl Success {
    pub fn to_protocol(&self) -> Result<String, serde_json::Error> {
        let arg: String = match self {
            Success::Connect => "hello proto=1".to_string(),
            
            Success::Quit => "bye".to_string(),

            Success::Chat
            | Success::GroupInvite
            | Success::GroupLeave => String::new(),

            Success::Look {data}
            | Success::Inventory {data}
            | Success::Attack {data}
            | Success::Defend {data}
            | Success::Flee {data}
            | Success::Status {data}
            | Success::Quest {data}
            | Success::Quests {data}=> serde_json::to_string(&data)?,

            Success::Move {new_room} => format!("room={}", new_room),

            Success::Who {players} => format!("players={}", players),

            Success::GroupCreate {name}
            | Success::GroupJoin {name} => format!("group={}", name),

            Success::Take {item} => format!("taken={}", item),

            Success::Drop {item} => format!("dropped={}", item),

            Success::Talk {msg} => msg.to_string(),
        };

        let message = if arg.is_empty() {
            "OK\n".to_string()
        } else {
            format!("OK {}\n", arg)
        };

        Ok(message)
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