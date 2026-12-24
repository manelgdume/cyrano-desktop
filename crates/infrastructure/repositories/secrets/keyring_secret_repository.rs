use async_trait::async_trait;
use cyrano_domain::exceptions::{SecretError, SecretResult};
use cyrano_domain::repositories::SecretRepository;
use keyring::Entry;
use tokio::task::spawn_blocking;

/// Secrets in the OS keychain (Windows Credential Manager, macOS Keychain, Secret Service).
/// No test covers it: it would touch the user's own.
#[derive(Debug, Default, Clone, Copy)]
pub struct KeyringSecretRepository;

impl KeyringSecretRepository {
    const SERVICE: &str = "dev.cyrano.app";

    pub fn new() -> Self {
        Self
    }

    fn entry(key: &str) -> SecretResult<Entry> {
        Entry::new(Self::SERVICE, key).map_err(Self::failure)
    }

    fn failure(error: keyring::Error) -> SecretError {
        SecretError::unavailable(format!("keychain: {error}"))
    }

    /// What the keychain gave; a secret that is not there is no failure.
    fn found<T>(result: keyring::Result<T>) -> SecretResult<Option<T>> {
        match result {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(Self::failure(error)),
        }
    }
}

#[async_trait]
impl SecretRepository for KeyringSecretRepository {
    async fn save(&self, key: &str, value: &str) -> SecretResult<()> {
        let entry = Self::entry(key)?;
        let value = value.to_string();
        spawn_blocking(move || entry.set_password(&value))
            .await
            .map_err(SecretError::unavailable)?
            .map_err(Self::failure)
    }

    async fn get(&self, key: &str) -> SecretResult<Option<String>> {
        let entry = Self::entry(key)?;
        let result = spawn_blocking(move || entry.get_password())
            .await
            .map_err(SecretError::unavailable)?;
        Self::found(result)
    }

    async fn delete(&self, key: &str) -> SecretResult<()> {
        let entry = Self::entry(key)?;
        let result = spawn_blocking(move || entry.delete_credential())
            .await
            .map_err(SecretError::unavailable)?;
        Self::found(result).map(|_| ())
    }
}
