/// Input of [`search_registry_command`](crate::commands::plugins::search_registry_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchRegistryCommandRequest {
    /// Part of the name to look for (3 characters or more).
    pub search: String,
    /// `nextCursor` of the previous page.
    pub cursor: Option<String>,
}
