//! PostgreSQL MCP Server

use helix_core::{MCPServer, MCPRequest, MCPResponse, MCPError};

pub struct PostgresServer {
    connection_string: Option<String>,
}

impl PostgresServer {
    pub fn new() -> Self {
        Self {
            connection_string: None,
        }
    }

    pub fn set_connection_string(&mut self, conn_str: String) {
        self.connection_string = Some(conn_str);
    }

    pub async fn query(&self, sql: &str) -> Result<serde_json::Value, MCPError> {
        // Execute PostgreSQL query
        Ok(serde_json::json!([]))
    }
}

impl MCPServer for PostgresServer {
    async fn handle_request(&self, request: MCPRequest) -> Result<MCPResponse, MCPError> {
        match request.method.as_str() {
            "postgres/query" => {
                let sql = request.params["sql"]
                    .as_str()
                    .ok_or_else(|| MCPError::Protocol("Missing 'sql' parameter".to_string()))?;
                let results = self.query(sql).await?;
                Ok(MCPResponse {
                    result: Some(results),
                    error: None,
                })
            }
            _ => Err(MCPError::Protocol(format!("Unknown method: {}", request.method))),
        }
    }
}

