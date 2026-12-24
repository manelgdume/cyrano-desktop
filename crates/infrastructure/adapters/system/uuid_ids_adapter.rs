use cyrano_domain::ports::GenerateId;
use uuid::Uuid;

/// Time-ordered UUIDs (version 7), so ids sort by creation in SQLite.
#[derive(Default)]
pub struct UuidIdsAdapter;

impl UuidIdsAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl GenerateId for UuidIdsAdapter {
    fn execute(&self) -> Uuid {
        Uuid::now_v7()
    }
}

#[cfg(test)]
#[path = "uuid_ids_adapter_tests.rs"]
mod tests;
