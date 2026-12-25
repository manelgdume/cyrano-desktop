use cyrano_domain::value_objects::ModelAnswer;

/// What [`StreamAgentTurnService`](crate::services::StreamAgentTurnService) returns.
pub struct StreamAgentTurnServiceResponse {
    pub answer: ModelAnswer,
}
