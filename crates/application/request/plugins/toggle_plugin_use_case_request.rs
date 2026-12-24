use cyrano_domain::entities::PluginId;

/// What [`TogglePluginUseCase`](crate::use_cases::plugins::TogglePluginUseCase) takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TogglePluginUseCaseRequest {
    pub id: PluginId,
    pub enabled: bool,
}
