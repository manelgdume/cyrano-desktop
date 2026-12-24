use crate::entities::{PermissionRequest, PermissionRequestId};
use crate::value_objects::PermissionDecision;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnswerPermissionRequestInput {
    pub id: PermissionRequestId,
    pub decision: PermissionDecision,
}

/// Answers a waiting request. Returns it, or `None` when no such request is waiting.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait AnswerPermissionRequest: Send + Sync {
    fn execute(&self, input: AnswerPermissionRequestInput) -> Option<PermissionRequest>;
}
