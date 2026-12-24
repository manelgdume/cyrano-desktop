use crate::request::GitTarget;

#[derive(Debug, Clone)]
pub struct CommitChangesUseCaseRequest {
    pub target: GitTarget,
    /// May be blank when amending, to keep the last commit's.
    pub message: String,
    /// Stage every change first, even when some are staged already.
    pub all: bool,
    /// Add to the last commit instead of making a new one.
    pub amend: bool,
    /// Add a `Signed-off-by` line to a new commit.
    pub signoff: bool,
    pub push: bool,
}
