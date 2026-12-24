use crate::services::PluginStatus;

/// What [`InstallPluginUseCase`](crate::use_cases::plugins::InstallPluginUseCase) gives back.
pub struct InstallPluginUseCaseResponse {
    pub plugin: PluginStatus,
}
