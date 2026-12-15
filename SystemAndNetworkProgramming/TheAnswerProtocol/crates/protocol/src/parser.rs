use crate::command::{Command, MessageScope};

fn parse_simple_command(str_packet: &str) -> Option<Command> {
    let mut words = str_packet.split_whitespace();

    match words.next() {
        Some("LOOK") => Some(Command::Look),
        Some("QUIT") => Some(Command::Quit),
        Some("WHO") => Some(Command::Who),
        Some("INVENTORY") => Some(Command::Inventory),
        Some("STATUS") => Some(Command::Status),
        Some("QUESTS") => Some(Command::Quests),
        Some("DEFEND") => Some(Command::Defend),
        Some("FLEE") => Some(Command::Flee),
        _ => None,
    }
}

// fn parse_move(str_packet: &str) -> Option<Command> {
// 	let mut words = str_packet.split_whitespace();

// 	match words.next() {
// 		Some("MOVE") => {
// 			Some(Command::Move {direction: words.next()?.to_string()})
// 		},
// 		_ => None,
// 	}
// }

fn parse_string_argument(str_packet: &str, count: usize) -> Option<Command> {
    if count != 2 {
        return None;
    }

    let mut words = str_packet.split_whitespace();

    match words.next() {
        Some("MOVE") => Some(Command::Move {
            direction: words.next()?.to_string(),
        }),
        Some("TAKE") => Some(Command::Take {
            item: words.next()?.to_string(),
        }),
        Some("DROP") => Some(Command::Drop {
            item: words.next()?.to_string(),
        }),
        Some("TALK") => Some(Command::Talk {
            name: words.next()?.to_string(),
        }),
        Some("ATTACK") => Some(Command::Attack {
            name: words.next()?.to_string(),
        }),
        Some("QUEST") => Some(Command::Quest {
            name: words.next()?.to_string(),
        }),
        _ => None,
    }
}

fn parse_group_command(str_packet: &str, count: usize) -> Option<Command> {
    let mut words = str_packet.split_whitespace();

    match (words.next(), words.next()) {
        (Some("GROUP"), Some("CREATE")) if count == 3 => Some(Command::GroupCreate {
            name: words.next()?.to_string(),
        }),
        (Some("GROUP"), Some("INVITE")) if count == 3 => {
            let player_name = words.next()?.to_string();
            Some(Command::GroupInvite { player_name })
        }
        (Some("GROUP"), Some("JOIN")) if count == 3 => Some(Command::GroupJoin {
            name: words.next()?.to_string(),
        }),
        (Some("GROUP"), Some("LEAVE")) if count == 2 => Some(Command::GroupLeave),
        _ => None,
    }
}

fn parse_chat(str_packet: &str, count: usize) -> Option<Command> {
    if count < 3 {
        return None;
    }

    let mut words = str_packet.split_whitespace();

    match words.next() {
        Some("CHAT") => match words.next() {
            Some("GLOBAL") => Some(Command::Chat {
                scope: MessageScope::Global,
                message: words.collect::<Vec<&str>>().join(" "),
            }),
            Some("ROOM") => Some(Command::Chat {
                scope: MessageScope::Room,
                message: words.collect::<Vec<&str>>().join(" "),
            }),
            Some("GROUP") => Some(Command::Chat {
                scope: MessageScope::Group,
                message: words.collect::<Vec<&str>>().join(" "),
            }),
            _ => None,
        },
        _ => None,
    }
}

fn parse_command(str_packet: String) -> Option<Command> {
    let str_packet = str_packet.strip_suffix("\n")?;

    let count = str_packet.split_whitespace().count();

    match count {
        0 => None,
        1 => parse_simple_command(str_packet),
        _ => parse_string_argument(&str_packet, count)
            .or_else(|| parse_group_command(str_packet, count))
            .or_else(|| parse_chat(str_packet, count)), // 2 => parse_move(str_packet)
                                                        // 	.or_else(|| parse_string_argument(&str_packet)),
                                                        // _ => parse_group_command(str_packet, count)
                                                        // 	.or_else(|| parse_chat(str_packet))
    }
}

fn parse_connect(str_packet: String) -> Option<Command> {
    let str_packet = str_packet.strip_suffix("\r\n")?;

    let count = str_packet.split_whitespace().count();

    match count {
        2 => {
            let mut words = str_packet.split_whitespace();

            match words.next() {
                Some("CONNECT") => Some(Command::Connect {
                    name: words.next().unwrap().to_string(),
                }),
                _ => None,
            }
        }
        _ => None,
    }
}

pub fn parse_packet(packet: String) -> Option<Command> {
    if packet.contains("CONNECT") {
        parse_connect(packet)
    } else {
        parse_command(packet)
    }
}

