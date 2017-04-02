use chrono::prelude::*;
use std::collections::HashMap;

//let pool = mysql::Pool::new();

pub struct Event {
    id: u32,
    period_id: u32,
    tournament_id: u32,
    team_home_id: u32,
    team_away_id: u32,
    occuted_on: DateTime<UTC>,
    winner: i32,
    point_home: i32,
    point_away: i32
}


pub struct Events {
    pub events: Vec<Event>,
    pub team_by_id: HashMap<u32, String>,
    pub tournament_by_id: HashMap<u32, String>
}
