//! Timer utilities

use tokio::time::{sleep, Duration};

pub async fn wait(duration_ms: u64) {
    sleep(Duration::from_millis(duration_ms)).await;
}

pub struct Timer {
    interval: Duration,
}

impl Timer {
    pub fn new(interval_ms: u64) -> Self {
        Self {
            interval: Duration::from_millis(interval_ms),
        }
    }

    pub async fn tick(&self) {
        sleep(self.interval).await;
    }
}

