use cyrano_domain::entities::ServerState;

/// What [`RestartPluginServerService`](crate::services::RestartPluginServerService) gives back.
pub struct RestartPluginServerServiceResponse {
    pub state: ServerState,
}
