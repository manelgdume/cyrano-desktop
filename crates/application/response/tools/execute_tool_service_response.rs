use cyrano_domain::entities::ToolOutcome;

/// What [`ExecuteToolService`](crate::services::ExecuteToolService) gives back.
pub struct ExecuteToolServiceResponse {
    pub outcome: ToolOutcome,
}
