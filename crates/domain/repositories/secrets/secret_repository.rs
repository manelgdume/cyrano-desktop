use crate::exceptions::SecretResult;
use async_trait::async_trait;

/// API keys and the tokens of plugins, each under its own key. They are never stored with the
/// rest of the data.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait SecretRepository: Send + Sync {
    async fn save(&self, key: &str, value: &str) -> SecretResult<()>;
    async fn get(&self, key: &str) -> SecretResult<Option<String>>;
    async fn delete(&self, key: &str) -> SecretResult<()>;
}
