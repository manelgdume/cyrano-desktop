use cyrano_domain::entities::ToolSpec;
use serde_json::{json, Value};

/// Tools as Chat Completions takes them, a format Ollama's own API shares.
pub(crate) struct ChatTools;

impl ChatTools {
    pub(crate) fn definitions(tools: &[ToolSpec]) -> Value {
        tools
            .iter()
            .map(|tool| {
                json!({"type": "function", "function": {
                    "name": tool.name, "description": tool.description, "parameters": tool.input_schema
                }})
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "chat_tools_tests.rs"]
mod tests;
