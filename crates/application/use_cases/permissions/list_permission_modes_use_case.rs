use crate::response::{ListPermissionModesUseCaseResponse, PermissionModeInfo};
use cyrano_domain::value_objects::PermissionMode;

/// The permission modes, with what each one means for the user and what the agent is told
/// (Settings › Permissions).
#[derive(Debug, Default)]
pub struct ListPermissionModesUseCase;

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListPermissionModesUseCase {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self) -> ListPermissionModesUseCaseResponse {
        ListPermissionModesUseCaseResponse {
            modes: PermissionMode::ALL
                .into_iter()
                .map(|mode| PermissionModeInfo {
                    mode,
                    label: mode.label(),
                    description: mode.description(),
                    instructions: mode.prompt_instructions(),
                    risky: mode.is_risky(),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
#[path = "list_permission_modes_use_case_tests.rs"]
mod tests;
