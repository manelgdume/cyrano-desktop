use cyrano_domain::entities::PluginId;

/// What [`UninstallPluginUseCase`](crate::use_cases::plugins::UninstallPluginUseCase) takes.
pub struct UninstallPluginUseCaseRequest {
    pub id: PluginId,
}
