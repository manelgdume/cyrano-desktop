use crate::request::GitTarget;

/// What [`UndoCommitUseCase`](crate::use_cases::git::UndoCommitUseCase) takes.
#[derive(Debug, Clone)]
pub struct UndoCommitUseCaseRequest {
    pub target: GitTarget,
}
