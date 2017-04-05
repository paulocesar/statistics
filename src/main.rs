extern crate chrono;
extern crate time;
extern crate mysql;

mod database;

mod models {
    pub mod tournament;
    pub mod event;
}

use std::env;
use database::Database;

fn main() {
    for argument in env::args() {
        println!("{}", argument);
    }

    let db: Database = Database::new();
    let t = match db.get_tournament("soccer", "england", "premier league") {
        Some(t) => t,
        None => panic!("Cannot find tournament")
    };

    let teams_by_id = db.get_teams_dictionary(t.id);
    let events = db.get_events(t.id);

    for (id, team) in &teams_by_id {
        println!("{}: {}", id, team);
    }


    for event in &events {
        println!("{}: {}", event.occurred_on, event.winner);
    }
}
