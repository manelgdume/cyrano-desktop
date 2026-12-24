use cyrano_domain::entities::Plugin;

/// What [`RestartPluginServerService`](crate::services::RestartPluginServerService) takes.
pub struct RestartPluginServerServiceRequest<'a> {
    pub plugin: &'a Plugin,
}
