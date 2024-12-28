//! MCP Protocol implementation

use serde::{Deserialize, Serialize};
use crate::{MCPRequest, MCPResponse};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitializeParams {
    pub protocol_version: String,
    pub capabilities: serde_json::Value,
    pub client_info: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitializeResult {
    pub protocol_version: String,
    pub capabilities: serde_json::Value,
    pub server_info: serde_json::Value,
}

pub fn handle_initialize(params: InitializeParams) -> InitializeResult {
    InitializeResult {
        protocol_version: params.protocol_version,
        capabilities: serde_json::json!({}),
        server_info: serde_json::json!({
            "name": "helix-mcp",
            "version": "0.1.0"
        }),
    }
}

