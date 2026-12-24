use cyrano_domain::entities::PluginId;

/// What [`RestartPluginUseCase`](crate::use_cases::plugins::RestartPluginUseCase) takes.
pub struct RestartPluginUseCaseRequest {
    pub id: PluginId,
}
