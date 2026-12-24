/// Input of [`search_sessions_command`](crate::commands::sessions::search_sessions_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchSessionsCommandRequest {
    pub query: String,
}
