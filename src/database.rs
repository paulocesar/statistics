use mysql;
use std::collections::HashMap;

pub struct Database {
    pool: mysql::Pool
}

impl Database {
    pub fn new() -> Database {
        let mut builder = mysql::OptsBuilder::new();
        builder.ip_or_hostname(Some("localhost"))
            .db_name(Some("karas"))
            .socket(Some("/Applications/XAMPP/xamppfiles/var/mysql/mysql.sock"))
            .user(Some("root"))
            .pass(Some("nonotion"));

        let opts = mysql::Opts::from(builder);

        Database { pool: mysql::Pool::new(opts).unwrap() }
    }

    pub fn get_dictionary(&self, table: &str, field_value: &str) -> HashMap<u32, String> {
        let mut m: HashMap<u32, String> = HashMap::new();

        &self.pool.prep_exec(
            "SELECT id, ".to_string() + &field_value.to_string() +
            " as value FROM " + &table,
            ()
        ).map(|result| {
            result.map(|x| x.unwrap()).map(|row| {
                let (id, value) = mysql::from_row(row);
                m.insert(id, value);
            });
        });

        m
    }
}
