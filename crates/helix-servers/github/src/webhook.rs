//! GitHub webhook handling

use serde_json::Value;

pub struct Webhook {
    pub event: String,
    pub payload: Value,
}

impl Webhook {
    pub fn from_json(json: &Value) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            event: json["event"].as_str().unwrap_or("").to_string(),
            payload: json.clone(),
        })
    }
}

