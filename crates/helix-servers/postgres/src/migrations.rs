//! Database migrations

pub struct Migration {
    pub version: u32,
    pub sql: &'static str,
}

pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        sql: "CREATE TABLE IF NOT EXISTS tools (id TEXT PRIMARY KEY, data TEXT)",
    },
];

