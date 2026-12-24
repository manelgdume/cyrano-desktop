use async_trait::async_trait;
use cyrano_domain::exceptions::SecretResult;
use cyrano_domain::repositories::SecretRepository;
use std::collections::HashMap;
use std::sync::Mutex;

/// Secrets kept in memory only (tests, demos).
#[derive(Default)]
pub struct InMemorySecretRepository {
    secrets: Mutex<HashMap<String, String>>,
}

impl InMemorySecretRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl SecretRepository for InMemorySecretRepository {
    async fn save(&self, key: &str, value: &str) -> SecretResult<()> {
        self.secrets.lock().unwrap().insert(key.into(), value.into());
        Ok(())
    }

    async fn get(&self, key: &str) -> SecretResult<Option<String>> {
        Ok(self.secrets.lock().unwrap().get(key).cloned())
    }

    async fn delete(&self, key: &str) -> SecretResult<()> {
        self.secrets.lock().unwrap().remove(key);
        Ok(())
    }
}

#[cfg(test)]
#[path = "in_memory_secret_repository_tests.rs"]
mod tests;
