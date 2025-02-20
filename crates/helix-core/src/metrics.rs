//! Metrics collection

pub struct Metrics {
    pub request_count: u64,
    pub error_count: u64,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            request_count: 0,
            error_count: 0,
        }
    }

    pub fn record_request(&mut self) {
        self.request_count += 1;
    }

    pub fn record_error(&mut self) {
        self.error_count += 1;
    }
}

