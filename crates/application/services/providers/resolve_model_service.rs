use crate::request::ResolveModelServiceRequest;
use crate::response::ResolveModelServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ListVisibleModelsService;
use cyrano_domain::exceptions::ProviderError;
use cyrano_domain::repositories::SettingsRepository;
use cyrano_domain::request::PickDefaultModelServiceRequest;
use cyrano_domain::services::PickDefaultModelService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ResolveModelService`] needs.
pub struct ResolveModelServiceDeps {
    pub settings: Arc<dyn SettingsRepository>,
    pub visible: Arc<ListVisibleModelsService>,
}

/// The model a session uses: its own, else the default from settings, else the best
/// available one.
pub struct ResolveModelService {
    deps: ResolveModelServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ResolveModelService {
    pub fn new(deps: ResolveModelServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: ResolveModelServiceRequest<'a>,
    ) -> Result<ResolveModelServiceResponse, DomainError> {
        let ResolveModelServiceRequest { session_model } = request;
        if let Some(picked) = session_model {
            return Ok(ResolveModelServiceResponse {
                model: picked.clone(),
            });
        }
        let settings = self.deps.settings.get().await?;
        let models = self.deps.visible.execute().await?;
        PickDefaultModelService::new()
            .execute(PickDefaultModelServiceRequest {
                configured: settings.default_model.as_ref(),
                available: &models.models,
            })
            .model
            .ok_or_else(|| {
                ProviderError::NoModel(
                    "No model available. Add an API key in Settings › API keys or start a \
                          local model server."
                        .into(),
                )
                .into()
            })
            .map(|model| ResolveModelServiceResponse { model })
    }
}

#[cfg(test)]
#[path = "resolve_model_service_tests.rs"]
mod tests;
