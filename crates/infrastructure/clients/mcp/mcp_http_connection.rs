use super::mcp_client::McpClient;
use super::mcp_wire::RpcResponse;
use cyrano_domain::exceptions::{PluginError, PluginResult};
use cyrano_shared::sse;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

/// A server reached at a URL (streamable HTTP).
pub(super) struct McpHttpConnection {
    url: String,
    headers: Vec<(String, String)>,
    /// The one the server gave, if it gave any.
    session: Mutex<Option<String>>,
    next: AtomicU64,
    http: reqwest::Client,
}

impl McpHttpConnection {
    pub(super) fn new(url: &str, headers: &[(String, String)]) -> PluginResult<Self> {
        Ok(Self {
            url: url.into(),
            headers: headers.to_vec(),
            session: Mutex::new(None),
            next: AtomicU64::new(1),
            http: reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(10))
                .build()
                .map_err(McpClient::failure)?,
        })
    }

    /// Sends a message and gives its response; `None` for a notification, which has none.
    pub(super) async fn post(&self, body: Value, timeout: Duration) -> PluginResult<Option<Value>> {
        let response = self.send(&body, timeout).await?;
        let Some(id) = body.get("id") else {
            return Ok(None);
        };
        let is_sse = response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .is_some_and(|kind| kind.starts_with("text/event-stream"));
        if is_sse {
            Self::response_in_stream(response, id).await.map(Some)
        } else {
            Ok(Some(response.json().await.map_err(McpClient::failure)?))
        }
    }

    /// Posts within the session the server gave, if it gave one, and keeps a new one.
    async fn send(&self, body: &Value, timeout: Duration) -> PluginResult<reqwest::Response> {
        let mut request = self
            .http
            .post(&self.url)
            .timeout(timeout)
            .header("Accept", "application/json, text/event-stream")
            .header("MCP-Protocol-Version", McpClient::PROTOCOL_VERSION)
            .json(body);
        for (name, value) in &self.headers {
            request = request.header(name, value);
        }
        if let Some(session) = self.session.lock().unwrap().clone() {
            request = request.header("Mcp-Session-Id", session);
        }
        let response = request.send().await.map_err(McpClient::failure)?;
        if let Some(session) = response
            .headers()
            .get("mcp-session-id")
            .and_then(|value| value.to_str().ok())
        {
            *self.session.lock().unwrap() = Some(session.to_string());
        }
        sse::check(response, "MCP")
            .await
            .map_err(PluginError::server_failed)
    }

    /// The first message with that id in an event stream.
    async fn response_in_stream(response: reqwest::Response, id: &Value) -> PluginResult<Value> {
        let mut found = None;
        sse::for_each_data(response, "MCP", PluginError::server_failed, |data| {
            if let Ok(message) = serde_json::from_str::<Value>(data) {
                if message.get("id") == Some(id) && found.is_none() {
                    found = Some(message);
                }
            }
            Ok(())
        })
        .await?;
        found.ok_or_else(|| McpClient::failure("no response from the server"))
    }

    pub(super) async fn request(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> PluginResult<Value> {
        let id = self.next.fetch_add(1, Ordering::SeqCst);
        let message = self
            .post(
                json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}),
                timeout,
            )
            .await?
            .unwrap_or(Value::Null);
        RpcResponse::outcome(&message).map_err(McpClient::failure)
    }
}
