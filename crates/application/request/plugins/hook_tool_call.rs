use serde_json::Value;

/// The tool call a hook runs for.
#[derive(Debug, Clone, Copy)]
pub struct HookToolCall<'a> {
    pub name: &'a str,
    pub input: &'a Value,
}
