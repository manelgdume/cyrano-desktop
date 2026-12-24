use cyrano_domain::entities::Settings;

/// What [`UpdateSettingsUseCase`](crate::use_cases::settings::UpdateSettingsUseCase) gives back.
pub struct UpdateSettingsUseCaseResponse {
    pub settings: Settings,
}
