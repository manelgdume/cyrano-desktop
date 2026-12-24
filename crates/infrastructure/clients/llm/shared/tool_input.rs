use cyrano_domain::value_objects::ToolArguments;
use serde_json::{json, Value};

/// A tool call's arguments, which some APIs send as JSON text.
pub(crate) struct ToolInput;

impl ToolInput {
    /// The arguments of a call; a call without any sends blank text.
    pub(crate) fn from_arguments(arguments: &str) -> Value {
        if arguments.trim().is_empty() {
            json!({})
        } else {
            Self::from_json(arguments)
        }
    }

    /// Invalid JSON goes to the tool as-is; the executor reports it to the model.
    fn from_json(text: &str) -> Value {
        serde_json::from_str(text).unwrap_or_else(|_| ToolArguments::from_invalid_json(text))
    }
}

#[cfg(test)]
#[path = "tool_input_tests.rs"]
mod tests;
