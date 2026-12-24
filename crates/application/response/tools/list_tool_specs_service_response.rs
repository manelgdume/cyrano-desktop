use cyrano_domain::entities::ToolSpec;

/// What [`ListToolSpecsService`](crate::services::ListToolSpecsService) gives back.
pub struct ListToolSpecsServiceResponse {
    pub specs: Vec<ToolSpec>,
}
