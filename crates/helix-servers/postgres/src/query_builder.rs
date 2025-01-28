//! SQL query builder

pub struct QueryBuilder {
    query: String,
}

impl QueryBuilder {
    pub fn new() -> Self {
        Self {
            query: String::new(),
        }
    }

    pub fn select(mut self, columns: &str) -> Self {
        self.query = format!("SELECT {}", columns);
        self
    }

    pub fn from(mut self, table: &str) -> Self {
        self.query = format!("{} FROM {}", self.query, table);
        self
    }

    pub fn build(self) -> String {
        self.query
    }
}

