use cyrano_domain::entities::PluginId;

/// What [`StopPluginServerService`](crate::services::StopPluginServerService) takes.
pub struct StopPluginServerServiceRequest {
    pub id: PluginId,
}
