use uuid::Uuid;

/// Source of new unique identifiers (UUID v7 in production, sequential in tests).
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait GenerateId: Send + Sync {
    fn execute(&self) -> Uuid;
}
