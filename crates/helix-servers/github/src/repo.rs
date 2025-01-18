//! GitHub repository operations

use serde_json::Value;

pub struct Repository {
    pub name: String,
    pub full_name: String,
    pub description: Option<String>,
    pub stars: u32,
}

impl Repository {
    pub fn from_json(json: &Value) -> Self {
        Self {
            name: json["name"].as_str().unwrap_or("").to_string(),
            full_name: json["full_name"].as_str().unwrap_or("").to_string(),
            description: json["description"].as_str().map(|s| s.to_string()),
            stars: json["stargazers_count"].as_u64().unwrap_or(0) as u32,
        }
    }
}

