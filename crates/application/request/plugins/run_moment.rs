use cyrano_domain::entities::PermissionRequest;
use cyrano_domain::value_objects::AgentRunEnd;

/// A moment of an agent's run that hooks can wait for, besides its tool calls.
#[derive(Debug, Clone, PartialEq)]
pub enum RunMoment {
    Started,
    PermissionRequested(PermissionRequest),
    Ended(AgentRunEnd),
}
