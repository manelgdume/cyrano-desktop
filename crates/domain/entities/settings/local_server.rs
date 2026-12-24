use serde::{Deserialize, Serialize};

/// A local model server (Settings › Local models).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalServer {
    /// `ollama` or `lmstudio`; also the provider id of its models.
    pub id: String,
    pub label: String,
    /// OpenAI-compatible base URL, ending in `/v1`.
    pub base_url: String,
    pub enabled: bool,
}

impl LocalServer {
    pub fn defaults() -> Vec<LocalServer> {
        vec![
            LocalServer {
                id: "ollama".into(),
                label: "Ollama".into(),
                base_url: "http://localhost:11434/v1".into(),
                enabled: true,
            },
            LocalServer {
                id: "lmstudio".into(),
                label: "LM Studio".into(),
                base_url: "http://localhost:1234/v1".into(),
                enabled: true,
            },
        ]
    }
}
