use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::DescribeAgentModeUseCaseResponse;
use cyrano_application::use_cases::agents::MockDescribeAgentModeUseCase;
use cyrano_domain::entities::ToolSpec;
use cyrano_domain::value_objects::{AgentMode, PromptVariable};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(describe_agent_mode: MockDescribeAgentModeUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(describe_agent_mode);
    app
}

/// With the mode as the UI writes it.
fn request(agent_mode: &str) -> DescribeAgentModeCommandRequest {
    from_value(json!({ "agentMode": agent_mode })).unwrap()
}

fn described() -> DescribeAgentModeUseCaseResponse {
    let tool = |name: &str| ToolSpec {
        name: name.into(),
        description: "A tool.".into(),
        input_schema: json!({"type": "object"}),
    };
    DescribeAgentModeUseCaseResponse {
        default_prompt: "You are Cyrano.".into(),
        variables: vec![PromptVariable::Project],
        tools: vec![tool("read_file"), tool("mcp__files__read")],
    }
}

#[tokio::test]
async fn it_describes_the_mode_it_is_asked_for() {
    for (agent_mode, expected) in [
        ("ask", AgentMode::Ask),
        ("agent", AgentMode::Agent),
        ("plan", AgentMode::Plan),
    ] {
        let mut describe_agent_mode = MockDescribeAgentModeUseCase::default();
        describe_agent_mode
            .expect_execute()
            .withf(move |request| request.agent_mode == expected)
            .times(1)
            .returning(|_| Ok(described()));
        let app = app_with(describe_agent_mode);

        let result = describe_agent_mode_command(app.state(), request(agent_mode)).await;

        assert!(result.is_ok(), "{agent_mode}");
    }
}

#[tokio::test]
async fn the_ui_gets_the_prompt_its_variables_and_the_tools_with_their_kind() {
    let mut describe_agent_mode = MockDescribeAgentModeUseCase::default();
    describe_agent_mode
        .expect_execute()
        .times(1)
        .returning(|_| Ok(described()));
    let app = app_with(describe_agent_mode);

    let response = describe_agent_mode_command(app.state(), request("ask"))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({
            "defaultPrompt": "You are Cyrano.",
            "variables": [{
                "placeholder": "{{project}}",
                "description": "Name of the project the session works in.",
            }],
            "tools": [
                {
                    "name": "read_file",
                    "description": "A tool.",
                    "kind": "read",
                    "inputSchema": {"type": "object"},
                },
                {
                    "name": "mcp__files__read",
                    "description": "A tool.",
                    "kind": "mcp",
                    "inputSchema": {"type": "object"},
                },
            ],
        })
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut describe_agent_mode = MockDescribeAgentModeUseCase::default();
    describe_agent_mode.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Unavailable,
            "the plugins cannot be read",
        ))
    });
    let app = app_with(describe_agent_mode);

    let error = describe_agent_mode_command(app.state(), request("ask"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the plugins cannot be read")
    );
}
