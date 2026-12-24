use cyrano_domain::entities::PermissionRequestId;
use cyrano_domain::value_objects::PermissionDecision;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvePermissionUseCaseRequest {
    pub id: PermissionRequestId,
    pub decision: PermissionDecision,
}
