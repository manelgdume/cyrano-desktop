use crate::services::PluginStatus;

/// What [`ListPluginsUseCase`](crate::use_cases::plugins::ListPluginsUseCase) gives back.
pub struct ListPluginsUseCaseResponse {
    pub plugins: Vec<PluginStatus>,
}
