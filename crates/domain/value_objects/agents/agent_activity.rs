use serde::{Deserialize, Serialize};

/// What an agent does while it writes nothing, when the user should know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentActivity {
    /// The provider failed, and it will be asked again. What it had written of that reply is lost.
    Retrying {
        /// Which of the `retries` this one is, from 1.
        retry: u32,
        retries: u32,
        wait_ms: u64,
        reason: String,
    },
    /// The conversation got too long, and is being summarized.
    Compacting,
}
