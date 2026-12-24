use crate::request::GitTarget;
use crate::use_cases::git::StageAction;

#[derive(Debug, Clone)]
pub struct ChangeFilesUseCaseRequest {
    pub target: GitTarget,
    pub action: StageAction,
    /// Empty means every changed file ("Stage all", "Discard all").
    pub paths: Vec<String>,
}
