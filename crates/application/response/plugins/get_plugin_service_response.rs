use cyrano_domain::entities::Plugin;

/// What [`GetPluginService`](crate::services::GetPluginService) gives back.
pub struct GetPluginServiceResponse {
    pub plugin: Plugin,
}
