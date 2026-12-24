use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::ListPluginsUseCaseResponse;
use cyrano_application::services::PluginStatus;
use cyrano_application::use_cases::plugins::MockListPluginsUseCase;
use cyrano_domain::entities::{Plugin, PluginId, ServerState, ToolSpec};
use cyrano_domain::value_objects::{HookEvent, McpTransport, PluginSpec};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const PLUGIN: PluginId = PluginId(Uuid::from_u128(1));

fn app_with(list_plugins: MockListPluginsUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_plugins);
    app
}

fn plugin(spec: PluginSpec) -> PluginStatus {
    PluginStatus {
        plugin: Plugin::new(
            PLUGIN,
            "Files",
            "Reads files",
            spec,
            Some("registry".into()),
            OffsetDateTime::UNIX_EPOCH,
        )
        .unwrap(),
        server: None,
    }
}

/// The two ways to reach an MCP server, as the UI writes them and as the app knows them.
fn servers() -> [(Value, PluginSpec); 2] {
    [
        (
            json!({"kind": "mcp", "transport": {
                "type": "stdio",
                "command": "npx",
                "args": ["files"],
                "env": [["ROOT", "/code"]],
                "secrets": ["TOKEN"],
            }}),
            PluginSpec::Mcp {
                transport: McpTransport::Stdio {
                    command: "npx".into(),
                    args: vec!["files".into()],
                    env: vec![("ROOT".into(), "/code".into())],
                    secrets: vec!["TOKEN".into()],
                },
            },
        ),
        (
            json!({"kind": "mcp", "transport": {
                "type": "http",
                "url": "https://mcp.dev",
                "headers": [["X-Team", "core"]],
                "secrets": ["TOKEN"],
            }}),
            PluginSpec::Mcp {
                transport: McpTransport::Http {
                    url: "https://mcp.dev".into(),
                    headers: vec![("X-Team".into(), "core".into())],
                    secrets: vec!["TOKEN".into()],
                },
            },
        ),
    ]
}

/// Every kind of plugin, in the same way.
fn specs() -> Vec<(Value, PluginSpec)> {
    let mut specs = Vec::from(servers());
    specs.extend([
        (
            json!({"kind": "skill", "content": "Be brief.", "applies": "always", "files": []}),
            PluginSpec::always_skill("Be brief."),
        ),
        (
            json!({
                "kind": "hook",
                "event": "pre_tool_use",
                "tools": ["bash"],
                "pattern": "git push",
                "command": "check",
            }),
            PluginSpec::Hook {
                event: HookEvent::PreToolUse,
                tools: vec!["bash".into()],
                pattern: Some("git push".into()),
                command: "check".into(),
            },
        ),
    ]);
    // The UI and the app give each event the same name.
    specs.extend(HookEvent::ALL.map(|event| {
        (
            json!({"kind": "hook", "event": event.as_str(), "tools": [], "pattern": null, "command": "log"}),
            PluginSpec::Hook {
                event,
                tools: vec![],
                pattern: None,
                command: "log".into(),
            },
        )
    }));
    specs
}

#[tokio::test]
async fn the_ui_gets_a_plugin_with_its_server() {
    let mut list_plugins = MockListPluginsUseCase::default();
    list_plugins.expect_execute().times(1).returning(|| {
        let tool = ToolSpec {
            name: "read".into(),
            description: "Reads a file".into(),
            input_schema: json!({}),
        };
        let server = ServerState {
            connected: true,
            tools: vec![tool],
            error: Some("slow".into()),
        };
        let status = PluginStatus {
            server: Some(server),
            ..plugin(PluginSpec::always_skill("Be brief."))
        };
        Ok(ListPluginsUseCaseResponse {
            plugins: vec![status],
        })
    });
    let app = app_with(list_plugins);

    let response = list_plugins_command(app.state()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"plugins": [{
            "id": PLUGIN,
            "name": "Files",
            "description": "Reads files",
            "spec": {"kind": "skill", "content": "Be brief.", "applies": "always", "files": []},
            "enabled": true,
            "source": "registry",
            "toolPattern": null,
            "server": {"connected": true, "tools": ["read"], "error": "slow"},
        }]})
    );
}

#[tokio::test]
async fn the_ui_gets_every_kind_of_plugin_whole() {
    let mut list_plugins = MockListPluginsUseCase::default();
    list_plugins.expect_execute().times(1).returning(|| {
        let plugins = specs().into_iter().map(|(_, spec)| plugin(spec)).collect();
        Ok(ListPluginsUseCaseResponse { plugins })
    });
    let app = app_with(list_plugins);

    let response = list_plugins_command(app.state()).await.unwrap();

    let sent: Vec<Value> = response
        .plugins
        .iter()
        .map(|plugin| to_value(&plugin.spec).unwrap())
        .collect();
    let expected: Vec<Value> = specs().into_iter().map(|(wire, _)| wire).collect();
    assert_eq!(sent, expected);
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_plugins = MockListPluginsUseCase::default();
    list_plugins
        .expect_execute()
        .times(1)
        .returning(|| Err(DomainError::new(ErrorKind::Unavailable, "the database is locked")));
    let app = app_with(list_plugins);

    let error = list_plugins_command(app.state()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the database is locked")
    );
}
