use crate::response::ScanLocalServersUseCaseResponse;
use cyrano_domain::ports::{ProbeLocalServer, ProbeLocalServerInput};
use cyrano_domain::repositories::CachedModelsRepository;
use cyrano_domain::repositories::SettingsRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ScanLocalServersUseCase`] needs.
pub struct ScanLocalServersUseCaseDeps {
    pub probe: Arc<dyn ProbeLocalServer>,
    pub settings: Arc<dyn SettingsRepository>,
    pub cached: Arc<dyn CachedModelsRepository>,
}

/// "Scan for servers": probes the known local servers (Ollama, LM Studio).
pub struct ScanLocalServersUseCase {
    deps: ScanLocalServersUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ScanLocalServersUseCase {
    pub fn new(deps: ScanLocalServersUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ScanLocalServersUseCaseResponse, DomainError> {
        let settings = self.deps.settings.get().await?;
        let mut servers = Vec::new();
        for server in &settings.local_servers {
            servers.push(
                self.deps
                    .probe
                    .execute(ProbeLocalServerInput {
                        id: &server.id,
                        base_url: &server.base_url,
                    })
                    .await,
            );
        }
        self.deps.cached.delete().await?;
        Ok(ScanLocalServersUseCaseResponse { servers })
    }
}

#[cfg(test)]
#[path = "scan_local_servers_use_case_tests.rs"]
mod tests;
