use crate::response::GetAppInfoUseCaseResponse;
use cyrano_shared::errors::DomainError;

/// What [`GetAppInfoUseCase`] needs.
pub struct GetAppInfoUseCaseDeps {
    pub version: String,
}

/// Returns static information about the running build (Settings › About).
pub struct GetAppInfoUseCase {
    deps: GetAppInfoUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl GetAppInfoUseCase {
    pub fn new(deps: GetAppInfoUseCaseDeps) -> Self {
        Self { deps }
    }

    pub fn execute(&self) -> Result<GetAppInfoUseCaseResponse, DomainError> {
        Ok(GetAppInfoUseCaseResponse {
            name: "Cyrano".into(),
            version: self.deps.version.clone(),
            license: "MIT".into(),
        })
    }
}

#[cfg(test)]
#[path = "get_app_info_use_case_tests.rs"]
mod tests;
