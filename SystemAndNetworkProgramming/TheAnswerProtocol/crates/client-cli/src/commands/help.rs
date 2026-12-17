use crate::commands::*;

pub fn create_help() -> HashMap<String, String> {
    let mut help: HashMap<String, String> = HashMap::new();
    help.insert("attack".to_string(), "Attack an NPC".to_string());
    help.insert(
        "drop".to_string(),
        "Drop an item from your inventory".to_string(),
    );
    help.insert(
        "chat".to_string(),
        "Chat with people in the server".to_string(),
    );
    help.insert(
        "group".to_string(),
        "Allows you to chose between 4 group commands".to_string(),
    );
    help.insert(
        "group create".to_string(),
        "Create a named group".to_string(),
    );
    help.insert(
        "group invite".to_string(),
        "Invite a player to your group".to_string(),
    );
    help.insert("group join".to_string(), "Join a group".to_string());
    help.insert(
        "group leave".to_string(),
        "Leave your current group".to_string(),
    );
    help.insert(
        "help".to_string(),
        "Display all commands and their function".to_string(),
    );
    help.insert(
        "inventory".to_string(),
        "Returns your current inventory".to_string(),
    );
    help.insert("look".to_string(), "Inspects the room, accessing to multiples infos, like the exits or the players in your room.".to_string());
    help.insert("move".to_string(), "Move to another room".to_string());
    help.insert("quest".to_string(), "Ask an NPC for a quest".to_string());
    help.insert(
        "quests".to_string(),
        "Returns all accepted quests, and their status".to_string(),
    );
    help.insert("quit".to_string(), "Quit the server".to_string());
    help.insert(
        "status".to_string(),
        "Returns your status info (HP, Max HP, ...)".to_string(),
    );
    help.insert(
        "take".to_string(),
        "Pick up an item in your room".to_string(),
    );
    help.insert("talk".to_string(), "Talk to a nearby NPC".to_string());
    help.insert(
        "who".to_string(),
        "Returns how many players are connected".to_string(),
    );
    help
}

pub fn help(dic: &mut HashMap<String, String>) -> Result<String, String> {
    let mut help = String::new();
    let mut commands: Vec<String> = Vec::new();
    for (k, v) in dic {
        commands.push(format!(
            "{}{k}{Reset}:\r\n- {Italic}{v}{Reset}\r\n",
            Bold + Red
        ));
    }
    commands.sort();
    for command in commands {
        help.push_str(command.as_str());
    }
    Ok(help)
}
