use cyrano_domain::ports::CurrentTime;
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

#[cfg(test)]
#[path = "system_clock_adapter_tests.rs"]
mod tests;
