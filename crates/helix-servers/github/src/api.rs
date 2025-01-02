//! GitHub API client

use reqwest::Client;
use serde_json::Value;

pub struct GitHubAPI {
    client: Client,
    token: Option<String>,
}

impl GitHubAPI {
    pub fn new(token: Option<String>) -> Self {
        Self {
            client: Client::new(),
            token,
        }
    }

    pub async fn list_repositories(&self) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
        let mut request = self.client.get("https://api.github.com/user/repos");
        
        if let Some(ref token) = self.token {
            request = request.bearer_auth(token);
        }
        
        let response = request.send().await?;
        let repos: Vec<Value> = response.json().await?;
        Ok(repos)
    }
}

