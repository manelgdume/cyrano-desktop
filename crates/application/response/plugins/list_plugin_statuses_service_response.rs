use crate::services::PluginStatus;

/// What [`ListPluginStatusesService`](crate::services::ListPluginStatusesService) gives back.
pub struct ListPluginStatusesServiceResponse {
    pub statuses: Vec<PluginStatus>,
}
