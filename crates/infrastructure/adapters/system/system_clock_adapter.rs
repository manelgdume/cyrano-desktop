use async_trait::async_trait;
use cyrano_domain::ports::{CurrentTime, WaitFor};
use std::time::Duration;
use time::OffsetDateTime;

/// The computer's clock.
#[derive(Default)]
pub struct SystemClockAdapter;

impl SystemClockAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl CurrentTime for SystemClockAdapter {
    fn execute(&self) -> OffsetDateTime {
        OffsetDateTime::now_utc()
    }
}

#[async_trait]
impl WaitFor for SystemClockAdapter {
    #[expect(clippy::disallowed_methods, reason = "waiting is what it is for")]
    async fn execute(&self, duration: Duration) {
        tokio::time::sleep(duration).await;
    }
}

#[cfg(test)]
#[path = "system_clock_adapter_tests.rs"]
mod tests;
