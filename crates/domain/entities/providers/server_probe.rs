use serde::{Deserialize, Serialize};

/// Result of probing a local model server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerProbe {
    pub id: String,
    pub base_url: String,
    pub reachable: bool,
    pub models: Vec<String>,
    pub error: Option<String>,
}
