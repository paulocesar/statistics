extern crate chrono;
extern crate time;
extern crate mysql;

mod database;
mod models;

use std::env;
use std::collections::HashMap;
use std::sync::Arc;
use std::thread;

use models::Event;
use database::Database;

fn get_argument (pos: usize, err: String) -> String {
    match env::args().nth(pos) {
        Some(x) => x,
        None => panic!(err)
    }
}

fn main() {
    let sport: String = get_argument(1, "please define a sport".to_string());
    let country: String = get_argument(2, "please define a country".to_string());
    let tournament: String = get_argument(3, "please define a tournament".to_string());

    let db: Database = Database::new();
    let t = match db.get_tournament(&sport, &country, &tournament) {
        Some(t) => t,
        None => panic!("Cannot find tournament")
    };

    let teams_by_id: Arc<HashMap<u32, String>> = Arc::new(db.get_teams_dictionary(t.id));
    let periods_by_id: Arc<HashMap<u32, String>> = Arc::new(db.get_periods_dictionary(t.id));
    let events: Arc<Vec<Event>> = Arc::new(db.get_events(t.id));

    let mut threads = Vec::new();
    for _ in 0..3 {
        let events_copy = events.clone();
        let teams_by_id_copy = teams_by_id.clone();
        let periods_by_id_copy = periods_by_id.clone();

        let t = thread::spawn(move || {
            println!("run");
            for event in events_copy.iter() {
                println!(
                    "{} - {} {} {} X {} {} - {} {} {}",
                    &event.occurred_on,
                    periods_by_id_copy.get(&event.period_id).unwrap(),
                    teams_by_id_copy.get(&event.team_home_id).unwrap(),
                    &event.point_home,
                    &event.point_away,
                    teams_by_id_copy.get(&event.team_away_id).unwrap(),
                    &event.odd_home,
                    &event.odd_draw,
                    &event.odd_away
                );
            }

            "done"
        });

        threads.push(t);
    }

    for t in threads {
        match t.join() {
            Ok(x) => println!("{}", x),
            Err(_) => panic!("bad thread")
        };
    }
}
