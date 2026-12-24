use cyrano_domain::entities::PermissionRule;

/// What [`ListPermissionRulesUseCase`](crate::use_cases::permissions::ListPermissionRulesUseCase) gives back.
pub struct ListPermissionRulesUseCaseResponse {
    pub rules: Vec<PermissionRule>,
}
