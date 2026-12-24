use cyrano_domain::value_objects::PermissionMode;

/// One permission mode and its texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionModeInfo {
    pub mode: PermissionMode,
    pub label: &'static str,
    /// What it means for the user.
    pub description: &'static str,
    /// What the agent is told: the prompt's `{{permissions}}`.
    pub instructions: &'static str,
    pub risky: bool,
}

/// What [`ListPermissionModesUseCase`](crate::use_cases::permissions::ListPermissionModesUseCase)
/// returns.
pub struct ListPermissionModesUseCaseResponse {
    pub modes: Vec<PermissionModeInfo>,
}
