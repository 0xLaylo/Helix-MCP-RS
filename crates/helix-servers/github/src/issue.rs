//! GitHub issue operations

use serde_json::Value;

pub struct Issue {
    pub number: u32,
    pub title: String,
    pub state: String,
}

impl Issue {
    pub fn from_json(json: &Value) -> Self {
        Self {
            number: json["number"].as_u64().unwrap_or(0) as u32,
            title: json["title"].as_str().unwrap_or("").to_string(),
            state: json["state"].as_str().unwrap_or("").to_string(),
        }
    }
}

