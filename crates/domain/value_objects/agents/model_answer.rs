use crate::value_objects::AgentTurn;

/// What a model answers to a conversation.
#[derive(Debug, Clone, PartialEq)]
pub enum ModelAnswer {
    Turn(AgentTurn),
    /// The conversation does not fit in its window. Why, as the provider says it.
    ContextExceeded(String),
}
