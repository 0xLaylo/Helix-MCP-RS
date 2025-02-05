//! Serialization utilities

use serde::{Deserialize, Serialize};
use crate::MCPRequest;

pub fn serialize_request(request: &MCPRequest) -> Result<String, serde_json::Error> {
    serde_json::to_string(request)
}

pub fn deserialize_request(data: &str) -> Result<MCPRequest, serde_json::Error> {
    serde_json::from_str(data)
}

