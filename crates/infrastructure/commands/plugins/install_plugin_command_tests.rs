use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::PluginResponse;
use cyrano_application::response::InstallPluginUseCaseResponse;
use cyrano_application::services::PluginStatus;
use cyrano_application::use_cases::plugins::MockInstallPluginUseCase;
use cyrano_domain::entities::{Plugin, PluginId};
use cyrano_domain::value_objects::{HookEvent, McpTransport, PluginSpec};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const PLUGIN: PluginId = PluginId(Uuid::from_u128(1));

fn app_with(install_plugin: MockInstallPluginUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(install_plugin);
    app
}

/// With the spec as the UI writes it.
fn request(spec: Value) -> InstallPluginCommandRequest {
    from_value(json!({
        "name": "Files",
        "description": "Reads files",
        "spec": spec,
        "source": "registry",
        "secrets": [{"name": "TOKEN", "value": "abc"}],
    }))
    .unwrap()
}

fn skill() -> Value {
    json!({"kind": "skill", "content": "Be brief.", "applies": "always"})
}

fn installed() -> PluginStatus {
    let spec = PluginSpec::always_skill("Be brief.");
    PluginStatus {
        plugin: Plugin::new(
            PLUGIN,
            "Files",
            "Reads files",
            spec,
            None,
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
            json!({"kind": "skill", "content": "Be brief.", "applies": "always"}),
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
async fn it_installs_the_plugin_with_its_secrets_and_gives_it() {
    let mut install_plugin = MockInstallPluginUseCase::default();
    install_plugin
        .expect_execute()
        .withf(|request| {
            let secrets = [("TOKEN".to_string(), "abc".to_string())];
            (request.name.as_str(), request.description.as_str()) == ("Files", "Reads files")
                && request.source.as_deref() == Some("registry")
                && request.secrets == secrets
        })
        .times(1)
        .returning(|_| Ok(InstallPluginUseCaseResponse { plugin: installed() }));
    let app = app_with(install_plugin);

    let response = install_plugin_command(app.state(), request(skill()))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"plugin": PluginResponse::from(installed())})
    );
}

#[tokio::test]
async fn every_kind_of_plugin_is_passed_on_whole() {
    for (spec, expected) in specs() {
        let mut install_plugin = MockInstallPluginUseCase::default();
        install_plugin
            .expect_execute()
            .withf(move |request| request.spec == expected)
            .times(1)
            .returning(|_| Ok(InstallPluginUseCaseResponse { plugin: installed() }));
        let app = app_with(install_plugin);

        let result = install_plugin_command(app.state(), request(spec.clone())).await;

        assert!(result.is_ok(), "{spec}");
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut install_plugin = MockInstallPluginUseCase::default();
    install_plugin.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::InvalidInput,
            "plugin.name: must be 1 to 60 characters",
        ))
    });
    let app = app_with(install_plugin);

    let error = install_plugin_command(app.state(), request(skill()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (
            IpcErrorKind::InvalidInput,
            "plugin.name: must be 1 to 60 characters"
        )
    );
}
