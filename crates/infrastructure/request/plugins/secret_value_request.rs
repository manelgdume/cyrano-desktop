/// The value of one of an MCP server's secrets (a token or an API key). It goes to the OS
/// keychain and is never stored or sent back.
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SecretValueRequest {
    pub name: String,
    pub value: String,
}
