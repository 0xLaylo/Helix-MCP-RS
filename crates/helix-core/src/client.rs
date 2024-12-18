//! MCP Client implementation

use crate::{MCPRequest, MCPResponse, MCPError};

pub struct Client {
    // Client state
}

impl Client {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn send(&self, request: MCPRequest) -> Result<MCPResponse, MCPError> {
        // Send request and await response
        Ok(MCPResponse {
            result: None,
            error: None,
        })
    }
}

