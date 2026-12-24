use crate::entities::{ModelUsage, SessionUsage, UsageEntry};
use crate::exceptions::StorageResult;
use async_trait::async_trait;
use time::OffsetDateTime;

/// The usage ledger: every call to a model. Nothing deletes from it.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait UsageRepository: Send + Sync {
    async fn create(&self, entry: &UsageEntry) -> StorageResult<()>;
    /// The most expensive first, from `since` or from the first call.
    async fn sum_by_model(&self, since: Option<OffsetDateTime>) -> StorageResult<Vec<ModelUsage>>;
    /// The most expensive first, from `since` or from the first call.
    async fn sum_by_session(&self, since: Option<OffsetDateTime>) -> StorageResult<Vec<SessionUsage>>;
}
