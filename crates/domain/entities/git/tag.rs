/// A name given to a commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    pub name: String,
    /// The first line of its message, or of its commit's.
    pub summary: String,
}
