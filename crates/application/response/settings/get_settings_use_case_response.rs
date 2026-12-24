use cyrano_domain::entities::Settings;

/// What [`GetSettingsUseCase`](crate::use_cases::settings::GetSettingsUseCase) gives back.
pub struct GetSettingsUseCaseResponse {
    pub settings: Settings,
}
