//! Example GitHub MCP server

use helix_servers_github::GitHubServer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut server = GitHubServer::new();
    server.set_token("your-token-here".to_string());
    
    let repos = server.list_repos().await?;
    println!("Repos: {:?}", repos);
    
    Ok(())
}

