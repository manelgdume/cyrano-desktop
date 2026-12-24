use cyrano_domain::entities::PermissionRuleId;

/// What [`DeletePermissionRuleUseCase`](crate::use_cases::permissions::DeletePermissionRuleUseCase) takes.
pub struct DeletePermissionRuleUseCaseRequest {
    pub id: PermissionRuleId,
}
