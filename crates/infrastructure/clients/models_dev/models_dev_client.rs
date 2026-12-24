use super::models_dev_wire::PriceIndex;
use cyrano_domain::exceptions::{ProviderError, ProviderResult};
use std::time::Duration;

/// Asks models.dev (<https://models.dev>) what the models cost. The list is the same for
/// everybody: nothing about the user goes in the request.
pub struct ModelsDevClient {
    url: String,
    http: reqwest::Client,
}

impl ModelsDevClient {
    /// The whole list, the only one it has.
    pub const URL: &str = "https://models.dev/api.json";
    /// An agent waits for it, once a day.
    const TIMEOUT: Duration = Duration::from_secs(10);

    pub fn new(url: &str) -> Self {
        Self {
            url: url.to_string(),
            http: reqwest::Client::builder()
                .user_agent(concat!("cyrano/", env!("CARGO_PKG_VERSION")))
                .timeout(Self::TIMEOUT)
                .build()
                .unwrap_or_default(),
        }
    }

    pub(crate) async fn list_providers(&self) -> ProviderResult<PriceIndex> {
        self.http
            .get(&self.url)
            .send()
            .await
            .and_then(|response| response.error_for_status())
            .map_err(Self::failure)?
            .json()
            .await
            .map_err(|error| Self::failure(format!("unexpected answer ({error})")))
    }

    fn failure(reason: impl std::fmt::Display) -> ProviderError {
        ProviderError::request_failed(format!("models.dev: {reason}"))
    }
}

#[cfg(test)]
#[path = "models_dev_client_tests.rs"]
mod tests;
