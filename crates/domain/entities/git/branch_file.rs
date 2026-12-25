/// A file as a branch has it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BranchFile {
    /// `None` when the branch does not have it, or it is binary.
    pub text: Option<String>,
    pub binary: bool,
}
