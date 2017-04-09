use chrono::prelude::*;

pub struct Tournament {
    pub id: u32,
    pub sport: String,
    pub country: String,
    pub name: String
}

pub struct Event {
    pub id: u32,
    pub period_id: u32,
    pub tournament_id: u32,
    pub team_home_id: u32,
    pub team_away_id: u32,
    pub occurred_on: DateTime<UTC>,
    pub winner: i32,
    pub point_home: i32,
    pub point_away: i32,
    pub odd_home: f32,
    pub odd_draw: f32,
    pub odd_away: f32
}
