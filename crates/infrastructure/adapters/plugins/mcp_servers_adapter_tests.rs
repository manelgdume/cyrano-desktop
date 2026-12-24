use super::*;
use cyrano_domain::value_objects::McpTransport;
use serde_json::{json, Value};
use tempfile::TempDir;

/// Written in the platform shell it would be fragile.
const SERVER: &str = r#"
import sys, json
for line in sys.stdin:
    message = json.loads(line)
    if "id" not in message: continue
    method, params = message["method"], message.get("params")
    if method == "initialize": result = {"protocolVersion": "2025-06-18", "capabilities": {}, "serverInfo": {"name": "t", "version": "1"}}
    elif method == "tools/list": result = {"tools": [{"name": "add", "description": "Adds", "inputSchema": {"type": "object"}}]}
    elif method == "tools/call": result = {"content": [{"type": "text", "text": str(params["arguments"]["a"] + params["arguments"]["b"])}]}
    else: result = {}
    print(json.dumps({"jsonrpc": "2.0", "id": message["id"], "result": result}), flush=True)
"#;

/// An adapter connected to a stdio server with one tool, `add`.
struct Setup {
    _folder: TempDir,
    adapter: McpServersAdapter,
    id: PluginId,
    tools: Vec<ToolSpec>,
}

impl Setup {
    /// `None` when there is no Python to run the server with.
    async fn new() -> Option<Self> {
        let python = if cfg!(windows) { "python" } else { "python3" };
        if let Err(error) = std::process::Command::new(python).arg("--version").output() {
            eprintln!("python not available ({error}); skipping");
            return None;
        }
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("server.py");
        std::fs::write(&path, SERVER).unwrap();
        let transport = McpTransport::Stdio {
            command: python.into(),
            args: vec![path.to_string_lossy().to_string()],
            env: vec![],
            secrets: vec![],
        };
        let adapter = McpServersAdapter::new();
        let id = PluginId(uuid::Uuid::now_v7());
        let input = ConnectMcpServerInput {
            id,
            transport: &transport,
        };
        let tools = ConnectMcpServer::execute(&adapter, input).await.unwrap();
        Some(Self {
            _folder: folder,
            adapter,
            id,
            tools,
        })
    }

    async fn call(&self, arguments: Value) -> PluginResult<McpCallResult> {
        let input = CallMcpToolInput {
            id: self.id,
            tool: "add",
            arguments,
        };
        CallMcpTool::execute(&self.adapter, input).await
    }
}

#[tokio::test]
async fn talks_to_a_stdio_server() {
    let Some(setup) = Setup::new().await else {
        return;
    };

    let arguments = json!({"a": 2, "b": 3});
    let result = setup.call(arguments).await.unwrap();

    assert_eq!(setup.tools[0].name, "add");
    assert_eq!(result.content, "5");
}

#[tokio::test]
async fn a_disconnected_server_takes_no_more_calls() {
    let Some(setup) = Setup::new().await else {
        return;
    };

    DisconnectMcpServer::execute(&setup.adapter, setup.id).await;

    let result = setup.call(json!({})).await;
    assert_eq!(result.err(), Some(McpClient::failure("server not connected")));
}
