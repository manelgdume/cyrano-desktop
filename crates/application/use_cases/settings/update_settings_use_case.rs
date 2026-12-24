use crate::request::UpdateSettingsUseCaseRequest;
use crate::response::UpdateSettingsUseCaseResponse;
use cyrano_domain::repositories::SettingsRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;
use tokio::sync::Mutex;

/// What [`UpdateSettingsUseCase`] needs.
pub struct UpdateSettingsUseCaseDeps {
    pub settings: Arc<dyn SettingsRepository>,
}

/// Applies the user's changes to the stored settings, validates and stores the result;
/// returns what was stored. Updates run one at a time, so none is lost.
pub struct UpdateSettingsUseCase {
    deps: UpdateSettingsUseCaseDeps,
    one_at_a_time: Mutex<()>,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl UpdateSettingsUseCase {
    pub fn new(deps: UpdateSettingsUseCaseDeps) -> Self {
        Self {
            deps,
            one_at_a_time: Mutex::new(()),
        }
    }

    pub async fn execute(
        &self,
        request: UpdateSettingsUseCaseRequest,
    ) -> Result<UpdateSettingsUseCaseResponse, DomainError> {
        let UpdateSettingsUseCaseRequest { patch } = request;
        let _turn = self.one_at_a_time.lock().await;
        let next = patch.apply_to(self.deps.settings.get().await?).validated()?;
        self.deps.settings.save(&next).await?;
        Ok(UpdateSettingsUseCaseResponse { settings: next })
    }
}

#[cfg(test)]
#[path = "update_settings_use_case_tests.rs"]
mod tests;
