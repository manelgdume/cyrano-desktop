/// Input of [`list_tags_command`](crate::commands::git::list_tags_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListTagsCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    /// Ask this remote, instead of listing the local tags.
    #[serde(default)]
    pub remote: Option<String>,
}
