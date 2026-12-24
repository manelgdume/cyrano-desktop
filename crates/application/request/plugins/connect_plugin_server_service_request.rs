use cyrano_domain::entities::Plugin;

/// What [`ConnectPluginServerService`](crate::services::ConnectPluginServerService) takes.
pub struct ConnectPluginServerServiceRequest<'a> {
    pub plugin: &'a Plugin,
}
