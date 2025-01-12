//! PostgreSQL connection management

use tokio_postgres::{NoTls, Client};

pub struct PostgresConnection {
    client: Option<Client>,
}

impl PostgresConnection {
    pub async fn connect(connection_string: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let (client, connection) = tokio_postgres::connect(connection_string, NoTls).await?;
        
        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("Connection error: {}", e);
            }
        });
        
        Ok(Self {
            client: Some(client),
        })
    }

    pub async fn query(&self, sql: &str) -> Result<Vec<tokio_postgres::Row>, Box<dyn std::error::Error>> {
        if let Some(ref client) = self.client {
            let rows = client.query(sql, &[]).await?;
            Ok(rows)
        } else {
            Err("Not connected".into())
        }
    }
}

