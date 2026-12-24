use crate::entities::{PermissionRule, PermissionRuleId};
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// The "always allow" allowlist, shared by every project.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait PermissionRuleRepository: Send + Sync {
    async fn create(&self, rule: &PermissionRule) -> StorageResult<()>;
    /// Oldest first.
    async fn list(&self) -> StorageResult<Vec<PermissionRule>>;
    async fn delete(&self, id: PermissionRuleId) -> StorageResult<()>;
}
