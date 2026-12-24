/// What became of a branch or worktree the user asked to delete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deletion {
    Done,
    /// It was kept, for the work that would be lost.
    Kept,
}
