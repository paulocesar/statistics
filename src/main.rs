extern crate chrono;
extern crate mysql;

use std::collections::HashMap;

mod database;
use database::Database;

mod events;
use events::Events;

fn main() {
    let db = Database::new();
    let events: events::Events = Events {
        events: vec!(),
        team_by_id: db.get_dictionary("teams", "name"),
        tournament_by_id: db.get_dictionary("tournaments", "name")
    };

    println!("Hello, 4bess!");
}
