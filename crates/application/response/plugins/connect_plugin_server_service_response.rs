use cyrano_domain::entities::ServerState;

/// What [`ConnectPluginServerService`](crate::services::ConnectPluginServerService) gives back.
pub struct ConnectPluginServerServiceResponse {
    pub state: ServerState,
}
