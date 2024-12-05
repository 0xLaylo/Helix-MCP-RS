//! GitHub MCP Server

use helix_core::{MCPServer, MCPRequest, MCPResponse, MCPError};

pub struct GitHubServer {
    token: Option<String>,
}

impl GitHubServer {
    pub fn new() -> Self {
        Self { token: None }
    }

    pub fn set_token(&mut self, token: String) {
        self.token = Some(token);
    }

    pub async fn list_repos(&self) -> Result<serde_json::Value, MCPError> {
        // List GitHub repositories
        Ok(serde_json::json!([]))
    }
}

impl MCPServer for GitHubServer {
    async fn handle_request(&self, request: MCPRequest) -> Result<MCPResponse, MCPError> {
        match request.method.as_str() {
            "github/list_repos" => {
                let repos = self.list_repos().await?;
                Ok(MCPResponse {
                    result: Some(repos),
                    error: None,
                })
            }
            _ => Err(MCPError::Protocol(format!("Unknown method: {}", request.method))),
        }
    }
}

