use std::collections::HashMap;
use time::Timespec;

use mysql;
use chrono::{DateTime, NaiveDateTime, UTC};

use models::Tournament;
use models::Event;

pub struct Database { pool: mysql::Pool }

impl Database {
    pub fn new() -> Database {
        let mut builder = mysql::OptsBuilder::new();
        builder.ip_or_hostname(Some("159.203.141.108"))
            .db_name(Some("karas_dev"))
            .user(Some("karas"))
            .pass(Some("e0d2e112b300de436c6d00a42a5d86900d470964"));

        let opts = mysql::Opts::from(builder);

        Database { pool: mysql::Pool::new(opts).unwrap() }
    }

    fn run(&self, query: &str) -> mysql::QueryResult<'static> {
        (&self).pool.prep_exec(query, ()).unwrap()
    }

    pub fn get_tournament(&self, sport: &str, country: &str, tournament: &str) -> Option<Tournament> {
        let query = format!("
            SELECT id, sport, country, name
            FROM tournaments
            WHERE
                sport = '{}' AND
                country = '{}' AND
                name = '{}'
        ", sport, country, tournament);

        let result = match (&self).run(&query).next() {
            Some(x) => x,
            None => return None
        };

        let (id, sport, country, name) = mysql::from_row(result.unwrap());
        Some(Tournament{ id: id, sport: sport, country: country, name: name })
    }

    pub fn get_teams_dictionary(&self, tournament_id: u32) -> HashMap<u32, String> {
        let query = format!("
            SELECT DISTINCT teams.id, teams.name
            FROM tournaments
            INNER JOIN periods ON periods.tournamentId = tournaments.id
            INNER JOIN events ON events.periodId = periods.id
            INNER JOIN teams ON events.teamHomeId = teams.id OR events.teamAwayId = teams.id
            WHERE tournaments.id = {}
        ", tournament_id);

        let mut m: HashMap<u32, String> = HashMap::new();

        for row in (&self).run(&query) {
            let (id, name) = mysql::from_row(row.unwrap());
            m.insert(id, name);
        }

        m
    }

    pub fn get_periods_dictionary(&self, tournament_id: u32) -> HashMap<u32, String> {
        let query = format!("
            SELECT DISTINCT periods.id, periods.period
            FROM tournaments
            INNER JOIN periods ON periods.tournamentId = tournaments.id
            WHERE tournaments.id = {}
        ", tournament_id);

        let mut m: HashMap<u32, String> = HashMap::new();

        for row in (&self).run(&query) {
            let (id, period) = mysql::from_row(row.unwrap());
            m.insert(id, period);
        }

        m
    }

    pub fn get_events (&self, tournament_id: u32) -> Vec<Event> {
        let query = format!("
            SELECT
                events.id AS id,
                periodId AS period_id,
                tournamentId AS tournament_id,
                teamHomeId AS team_home_id,
                teamAwayId AS team_away_id,
                occurredOn AS occuted_on,
                winner AS winner,
                pointHome AS point_home,
                pointAway AS point_away,
                COALESCE(oddHome, 1) AS odd_home,
                COALESCE(oddDraw, 1) AS odd_draw,
                COALESCE(oddAway, 1) AS odd_away
            FROM tournaments
            INNER JOIN periods ON periods.tournamentId = tournaments.id
            INNER JOIN events ON events.periodId = periods.id
            LEFT JOIN matchOdds ON matchOdds.eventId = events.id
                AND matchOdds.bookmaker = 'oddsPortal'
            WHERE tournaments.id = {}
            ORDER BY occurredOn
        ", tournament_id);

        let mut events = Vec::new();

        for row in (&self).run(&query) {
            let (
                id, period_id, tournament_id, team_home_id, team_away_id,
                occurred_on, winner, point_home, point_away,
                odd_home, odd_draw, odd_away
            ) = mysql::from_row(row.unwrap());

            let ts: Timespec = occurred_on;
            let formated_date = NaiveDateTime::from_timestamp(ts.sec, ts.nsec as u32);

            events.push(Event {
                id: id, period_id: period_id, tournament_id: tournament_id,
                team_home_id: team_home_id, team_away_id: team_away_id,
                winner: winner, point_home: point_home, point_away: point_away,
                occurred_on: DateTime::<UTC>::from_utc(formated_date ,UTC),
                odd_home: odd_home, odd_draw: odd_draw, odd_away: odd_away
            });
        }

        return events;
    }
}
