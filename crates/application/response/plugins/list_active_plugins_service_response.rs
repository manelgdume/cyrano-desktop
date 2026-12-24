use cyrano_domain::entities::Plugin;

/// What [`ListActivePluginsService`](crate::services::ListActivePluginsService) gives back.
pub struct ListActivePluginsServiceResponse {
    pub plugins: Vec<Plugin>,
}
