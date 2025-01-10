//! Streaming support for MCP

use tokio::sync::mpsc;
use crate::MCPResponse;

pub struct Stream {
    sender: mpsc::Sender<MCPResponse>,
    receiver: mpsc::Receiver<MCPResponse>,
}

impl Stream {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel(100);
        Self { sender, receiver }
    }

    pub fn sender(&self) -> mpsc::Sender<MCPResponse> {
        self.sender.clone()
    }

    pub async fn recv(&mut self) -> Option<MCPResponse> {
        self.receiver.recv().await
    }
}

