extern crate chrono;
use std::collections::HashMap;

mod events;

fn main() {
    let events: events::Events = events::Events {
        events: vec!(),
        team_id_by_name: HashMap::new(),
        tournament_id_by_name: HashMap::new()
    };

    println!("Hello, 4bess!");
}
