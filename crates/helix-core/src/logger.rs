//! Logging utilities

pub struct Logger {
    level: LogLevel,
}

#[derive(Clone, Copy)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl Logger {
    pub fn new(level: LogLevel) -> Self {
        Self { level }
    }

    pub fn info(&self, message: &str) {
        println!("[INFO] {}", message);
    }

    pub fn error(&self, message: &str) {
        eprintln!("[ERROR] {}", message);
    }
}

