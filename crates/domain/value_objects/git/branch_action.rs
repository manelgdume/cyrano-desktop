/// What to do with the branches of a repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BranchAction {
    /// Bring another branch's commits into the current one.
    Merge { branch: String },
    /// Move the current branch's commits on top of another one.
    Rebase { onto: String },
    /// Rename the current branch.
    Rename { name: String },
    /// Delete a local branch. Without `force` it is kept if its commits are nowhere else.
    Delete { branch: String, force: bool },
    /// Delete a branch (`origin/x`) from its remote.
    DeleteRemote { branch: String },
}
