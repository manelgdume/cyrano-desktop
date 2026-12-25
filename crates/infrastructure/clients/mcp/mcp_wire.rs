//! The JSON-RPC messages of the protocol.

use base64::prelude::{Engine, BASE64_STANDARD};
use cyrano_domain::entities::{McpCallResult, ToolSpec};
use cyrano_shared::json::{Lenient, LenientList};
use serde::Deserialize;
use serde_json::{json, Value};

/// The outcome in a JSON-RPC response.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct RpcResponse {
    pub(super) result: Value,
    #[serde(deserialize_with = "Lenient::present")]
    pub(super) error: Option<RpcError>,
}

impl RpcResponse {
    /// What the request got: its result, or why it failed.
    pub(super) fn outcome(message: &Value) -> Result<Value, String> {
        let response: Self = Lenient::read(message);
        match response.error {
            Some(error) => Err(error.message.0.unwrap_or_else(|| "error".into())),
            None => Ok(response.result),
        }
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct RpcError {
    pub(super) message: Lenient<Option<String>>,
}

/// One page of `tools/list`.
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct ToolPage {
    pub(super) tools: LenientList<ListedTool>,
    pub(super) next_cursor: Lenient<Option<String>>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct ListedTool {
    pub(super) name: Lenient<Option<String>>,
    pub(super) description: Lenient<String>,
    #[serde(default = "ListedTool::no_arguments")]
    pub(super) input_schema: Value,
}

impl ListedTool {
    fn no_arguments() -> Value {
        json!({"type": "object", "properties": {}})
    }

    /// `None` without a name.
    pub(super) fn spec(&self) -> Option<ToolSpec> {
        Some(ToolSpec {
            name: self.name.0.clone()?,
            description: self.description.0.clone(),
            input_schema: self.input_schema.clone(),
        })
    }
}

/// The result of `tools/call`.
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct ToolResult {
    pub(super) content: LenientList<ContentBlock>,
    pub(super) is_error: Lenient<bool>,
}

impl ToolResult {
    /// The result as text for the model. Structured content stands in when nothing else came.
    pub(super) fn read(result: &Value) -> McpCallResult {
        let Self { content, is_error } = Lenient::read(result);
        let blocks: Vec<String> = content.iter().filter_map(ContentBlock::as_text).collect();
        let structured = result.get("structuredContent").filter(|_| blocks.is_empty());
        McpCallResult {
            content: structured.map_or_else(|| blocks.join("\n"), Value::to_string),
            is_error: *is_error,
            images: content.iter().filter_map(ContentBlock::image).collect(),
        }
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ContentBlock {
    #[serde(rename = "type")]
    pub(super) kind: Lenient<Option<String>>,
    pub(super) text: Lenient<String>,
    /// Of an image, in base64.
    pub(super) data: Lenient<String>,
    pub(super) uri: Lenient<Option<String>>,
    pub(super) resource: Lenient<EmbeddedResource>,
}

impl ContentBlock {
    fn image(&self) -> Option<Vec<u8>> {
        let is_image = self.kind.as_deref() == Some("image");
        is_image.then(|| BASE64_STANDARD.decode(self.data.as_str()).ok())?
    }

    /// As text for the model; `None` without a type.
    fn as_text(&self) -> Option<String> {
        Some(match self.kind.as_deref()? {
            "text" => self.text.to_string(),
            "resource" => match &*self.resource.text {
                Some(text) => text.clone(),
                None => format!("[resource {}]", self.resource.uri.as_deref().unwrap_or("?")),
            },
            "resource_link" => format!("[link {}]", self.uri.as_deref().unwrap_or("?")),
            other => format!("[{other} content]"),
        })
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct EmbeddedResource {
    pub(super) text: Lenient<Option<String>>,
    pub(super) uri: Lenient<Option<String>>,
}

/// A request from the server.
pub(super) struct ServerRequest;

impl ServerRequest {
    /// Its answer.
    pub(super) fn answer(id: &Value, method: &Value) -> Value {
        match method.as_str() {
            Some("ping") => json!({"jsonrpc": "2.0", "id": id, "result": {}}),
            Some("roots/list") => json!({"jsonrpc": "2.0", "id": id, "result": {"roots": []}}),
            _ => {
                json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "method not supported"}})
            }
        }
    }
}

#[cfg(test)]
#[path = "mcp_wire_tests.rs"]
mod tests;
