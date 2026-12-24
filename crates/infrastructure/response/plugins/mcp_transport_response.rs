use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum McpTransportResponse {
    Stdio {
        command: String,
        args: Vec<String>,
        env: Vec<(String, String)>,
        /// Variables whose values live in the OS keychain.
        secrets: Vec<String>,
    },
    Http {
        url: String,
        headers: Vec<(String, String)>,
        /// Headers whose values live in the OS keychain.
        secrets: Vec<String>,
    },
}
