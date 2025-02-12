//! Connection pool management

use tokio_postgres::NoTls;
use deadpool_postgres::{Pool, Config};

pub async fn create_pool(connection_string: &str) -> Result<Pool, Box<dyn std::error::Error>> {
    let config = Config::from_str(connection_string)?;
    let pool = config.create_pool(None, NoTls)?;
    Ok(pool)
}

