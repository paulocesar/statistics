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

fn get_argument (pos: usize, err: String) -> String {
    match env::args().nth(pos) {
        Some(x) => x,
        None => panic!(err)
    }
}

fn main() {
    let sport = get_argument(1, "please define a sport".to_string());
    let country = get_argument(2, "please define a country".to_string());
    let tournament = get_argument(3, "please define a tournament".to_string());

    let db: Database = Database::new();
    let t = match db.get_tournament(&sport, &country, &tournament) {
        Some(t) => t,
        None => panic!("Cannot find tournament")
    };

    let teams_by_id = db.get_teams_dictionary(t.id);
    for (id, team) in &teams_by_id {
        println!("{}: {}", id, team);
    }

    let events = db.get_events(t.id);
    for event in &events {
        println!(
            "{} - {} {} X {} {}",
            &event.occurred_on,
            teams_by_id.get(&event.team_home_id).unwrap(),
            &event.point_home,
            &event.point_away,
            teams_by_id.get(&event.team_away_id).unwrap()
        );
    }
}
