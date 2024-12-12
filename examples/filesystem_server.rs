//! Example filesystem MCP server

use helix_servers_filesystem::FilesystemServer;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = FilesystemServer::new(PathBuf::from("/tmp"));
    let content = server.read_file("test.txt").await?;
    println!("Content: {}", content);
    
    Ok(())
}

