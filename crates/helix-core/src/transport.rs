//! Transport layer for MCP

use tokio::io::{AsyncRead, AsyncWrite};

pub trait Transport: AsyncRead + AsyncWrite + Send + Sync {}

pub struct StdioTransport {
    // Standard I/O transport
}

impl StdioTransport {
    pub fn new() -> Self {
        Self {}
    }
}

impl Transport for StdioTransport {}

