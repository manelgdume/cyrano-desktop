use cyrano_domain::entities::PluginId;

/// What [`GetPluginService`](crate::services::GetPluginService) takes.
pub struct GetPluginServiceRequest {
    pub id: PluginId,
}
