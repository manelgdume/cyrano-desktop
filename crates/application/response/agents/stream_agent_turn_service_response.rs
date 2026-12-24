use cyrano_domain::value_objects::AgentTurn;

/// What [`StreamAgentTurnService`](crate::services::StreamAgentTurnService) returns.
pub struct StreamAgentTurnServiceResponse {
    pub turn: AgentTurn,
}
