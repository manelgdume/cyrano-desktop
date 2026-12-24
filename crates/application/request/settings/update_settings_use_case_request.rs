use cyrano_domain::entities::SettingsPatch;

/// What [`UpdateSettingsUseCase`](crate::use_cases::settings::UpdateSettingsUseCase) takes.
pub struct UpdateSettingsUseCaseRequest {
    /// Only the settings the user changed.
    pub patch: SettingsPatch,
}
