use cyrano_domain::value_objects::AgentTurn;

/// What [`AskAgentModelService`](crate::services::AskAgentModelService) returns.
#[derive(Debug)]
pub struct AskAgentModelServiceResponse {
    pub turn: AgentTurn,
}
