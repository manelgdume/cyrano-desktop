use crate::entities::Settings;
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// The app's settings.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait SettingsRepository: Send + Sync {
    async fn save(&self, settings: &Settings) -> StorageResult<()>;
    /// `Settings::default()` when nothing was saved yet.
    async fn get(&self) -> StorageResult<Settings>;
}
