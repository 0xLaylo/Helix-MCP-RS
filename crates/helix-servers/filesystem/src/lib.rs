//! Filesystem MCP Server

use helix_core::{MCPServer, MCPRequest, MCPResponse, MCPError};
use std::path::PathBuf;

pub struct FilesystemServer {
    root: PathBuf,
}

impl FilesystemServer {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub async fn read_file(&self, path: &str) -> Result<String, MCPError> {
        let full_path = self.root.join(path);
        tokio::fs::read_to_string(full_path)
            .await
            .map_err(|e| MCPError::Connection(format!("Failed to read file: {}", e)))
    }
}

impl MCPServer for FilesystemServer {
    async fn handle_request(&self, request: MCPRequest) -> Result<MCPResponse, MCPError> {
        match request.method.as_str() {
            "filesystem/read" => {
                let path = request.params["path"].as_str().ok_or_else(|| {
                    MCPError::Protocol("Missing 'path' parameter".to_string())
                })?;
                let content = self.read_file(path).await?;
                Ok(MCPResponse {
                    result: Some(serde_json::json!({ "content": content })),
                    error: None,
                })
            }
            _ => Err(MCPError::Protocol(format!("Unknown method: {}", request.method))),
        }
    }
}

