/// Another copy of the repository that branches are pushed to and pulled from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remote {
    pub name: String,
    /// Without the password or token it may carry.
    pub url: String,
}
