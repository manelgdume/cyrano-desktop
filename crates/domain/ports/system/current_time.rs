use time::OffsetDateTime;

/// Source of the current time. Faked in tests.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait CurrentTime: Send + Sync {
    fn execute(&self) -> OffsetDateTime;
}
