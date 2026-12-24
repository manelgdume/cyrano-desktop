use crate::value_objects::Verdict;

/// What [`EvaluatePermissionService`](crate::services::EvaluatePermissionService) gives back.
pub struct EvaluatePermissionServiceResponse {
    pub verdict: Verdict,
}
