//! Simple MCP server example

use helix_core::{MCPServerImpl, MCPRequest, MCPResponse, MCPError};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = MCPServerImpl::new();
    
    let request = MCPRequest {
        method: "test".to_string(),
        params: serde_json::json!({}),
    };
    
    let response = server.handle_request(request).await?;
    println!("Response: {:?}", response);
    
    Ok(())
}

