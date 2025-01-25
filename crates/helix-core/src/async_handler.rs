//! Async request handler

use std::future::Future;
use crate::{MCPRequest, MCPResponse, MCPError};

pub type AsyncHandler = Box<dyn Fn(MCPRequest) -> std::pin::Pin<Box<dyn Future<Output = Result<MCPResponse, MCPError>> + Send>> + Send + Sync>;

pub struct AsyncHandlerRegistry {
    handlers: std::collections::HashMap<String, AsyncHandler>,
}

impl AsyncHandlerRegistry {
    pub fn new() -> Self {
        Self {
            handlers: std::collections::HashMap::new(),
        }
    }

    pub fn register(&mut self, method: String, handler: AsyncHandler) {
        self.handlers.insert(method, handler);
    }
}

