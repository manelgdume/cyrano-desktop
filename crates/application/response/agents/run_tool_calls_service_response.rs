use cyrano_domain::value_objects::TurnEnd;

/// What [`RunToolCallsService`](crate::services::RunToolCallsService) returns.
pub struct RunToolCallsServiceResponse {
    /// How the turn ends, when a tool such as `present_plan` ends it.
    pub turn_end: Option<TurnEnd>,
}
