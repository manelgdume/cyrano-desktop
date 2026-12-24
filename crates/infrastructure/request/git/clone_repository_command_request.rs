/// Input of [`clone_repository_command`](crate::commands::git::clone_repository_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CloneRepositoryCommandRequest {
    /// A URL, `user@host:path`, or a folder.
    pub url: String,
    /// The existing folder it is cloned inside of.
    pub parent: String,
}
