use serde_json::{Value, json};

pub enum Event {
    // ATTENTION TOUTE LA DATA EST EN JSON
    PresenceEnter { scope: EventScope, data: Value }, // ROOM data = {"id": "room", "player": "name"}
    PresenceLeave { scope: EventScope, data: Value }, // ROOM data = {"id": "room", "player": "name"}
    Invite { scope: EventScope, data: Value },        // GROUP data = {"player": name}
    Join { scope: EventScope, data: Value },          // GROUP data = {"player": name}
    Leave { scope: EventScope, data: Value },         //GROUP {"player": name}
    Chat { scope: EventScope, data: Value }, // ROOM//GROUP//GLOBAL// data = {"id_room": None/"id_room", "player": "name", "message": "plein de mots"}
    Players { scope: EventScope, data: Value }, // STATS data = {"count": int, "player": "name"}
}

pub enum EventScope {
    Stats,
    Global,
    Room,
    Group,
}

impl Event {
    fn info(&self) -> (String, &EventScope, String) {
        let (event_type, scope, data) = match self {
            Event::PresenceEnter { scope, data } => ("PRESENCE ENTER", scope, data),
            Event::PresenceLeave { scope, data } => ("PRESENCE LEAVE", scope, data),
            Event::Invite { scope, data } => ("INVITE", scope, data),
            Event::Join { scope, data } => ("JOIN", scope, data),
            Event::Leave { scope, data } => ("LEAVE", scope, data),
            Event::Chat { scope, data } => ("CHAT", scope, data),
            Event::Players { scope, data } => ("", scope, data),
        };

        (
            event_type.to_string(),
            scope,
            serde_json::to_string(data).unwrap(),
        )
    }

    // event-line = "EVT" SP scope SP event-type SP event-data LF
    pub fn to_protocol(&self) -> (&EventScope, String) {
        let (event_type, scope, data) = self.info();

        (
            scope,
            format!("EVT {} {} {}\n", scope.to_protocol(), event_type, data),
        )
    }
}

impl EventScope {
    pub fn to_protocol(&self) -> String {
        match self {
            EventScope::Stats => "STATS".to_string(),
            EventScope::Global => "GLOBAL".to_string(),
            EventScope::Room => "ROOM".to_string(),
            EventScope::Group => "GROUP".to_string(),
        }
    }
}

pub fn create_data_room(id_room: &str, player: &str) -> Value {
    json!({
        "id": id_room,
        "player": player
    })
}

pub fn create_data_chat(id_room: Option<&str>, player: &str, message: &str) -> Value {
    json!({
        "id_room": id_room,
        "player": player,
        "message": message
    })
}

pub fn create_players_data(count: u16, player: &str) -> Value {
    json!({
        "count": count,
        "player": player
    })
}

pub fn create_data_group(name: &str) -> Value {
    json!({
        "player": name
    })
}
