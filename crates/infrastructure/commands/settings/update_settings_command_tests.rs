use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::SettingsResponse;
use cyrano_application::response::UpdateSettingsUseCaseResponse;
use cyrano_application::use_cases::settings::MockUpdateSettingsUseCase;
use cyrano_domain::entities::{
    AgentModeSettings, CustomEndpoint, CustomEndpointId, LocalServer, Settings, SettingsPatch,
};
use cyrano_domain::value_objects::{AgentMode, Change, Effort, ModelRef, PermissionMode, Theme};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const ENDPOINT: CustomEndpointId = CustomEndpointId(Uuid::from_u128(1));

fn app_with(update_settings: MockUpdateSettingsUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(update_settings);
    app
}

/// With the patch as the UI writes it.
fn request(patch: Value) -> UpdateSettingsCommandRequest {
    from_value(json!({ "patch": patch })).unwrap()
}

fn settings() -> Settings {
    Settings {
        profile_name: Some("Ada".into()),
        ..Settings::default()
    }
}

/// The use case gets the patch the UI sent as this one.
async fn check(patch: Value, expected: SettingsPatch) {
    let mut update_settings = MockUpdateSettingsUseCase::default();
    update_settings
        .expect_execute()
        .withf(move |request| request.patch == expected)
        .times(1)
        .returning(|_| Ok(UpdateSettingsUseCaseResponse { settings: settings() }));
    let app = app_with(update_settings);

    let result = update_settings_command(app.state(), request(patch.clone())).await;

    assert!(result.is_ok(), "{patch}");
}

/// Every setting, as the UI writes it.
fn everything() -> Value {
    json!({
        "profileName": {"type": "set", "value": "Ada"},
        "theme": "system",
        "language": "es",
        "permissionMode": "never_ask",
        "maxParallelAgents": 3,
        "worktreePerAgent": false,
        "defaultModel": {"type": "set", "value": "anthropic/claude-opus-5-5"},
        "effort": "low",
        "hiddenModels": ["openai/gpt-5"],
        "localServers": [{
            "id": "ollama",
            "label": "Local",
            "baseUrl": "http://localhost:11434/v1",
            "enabled": true,
        }],
        "customEndpoints": [{"id": ENDPOINT, "name": "Team", "baseUrl": "https://llm.dev/v1"}],
        "agentModes": {"ask": {"prompt": "Answer."}, "agent": {"prompt": null}, "plan": {"prompt": "Plan."}},
    })
}

#[tokio::test]
async fn every_setting_is_passed_on() {
    let prompt = |prompt: &str| AgentModeSettings {
        prompt: Some(prompt.into()),
    };
    let expected = SettingsPatch {
        profile_name: Change::Set("Ada".into()),
        theme: Some(Theme::System),
        language: Some("es".into()),
        permission_mode: Some(PermissionMode::NeverAsk),
        max_parallel_agents: Some(3),
        worktree_per_agent: Some(false),
        default_model: Change::Set(ModelRef::new("anthropic", "claude-opus-5-5")),
        effort: Some(Effort::Low),
        hidden_models: Some(vec!["openai/gpt-5".into()]),
        local_servers: Some(vec![LocalServer {
            id: "ollama".into(),
            label: "Local".into(),
            base_url: "http://localhost:11434/v1".into(),
            enabled: true,
        }]),
        custom_endpoints: Some(vec![CustomEndpoint {
            id: ENDPOINT,
            name: "Team".into(),
            base_url: "https://llm.dev/v1".into(),
        }]),
        agent_modes: vec![
            (AgentMode::Ask, prompt("Answer.")),
            (AgentMode::Agent, AgentModeSettings::default()),
            (AgentMode::Plan, prompt("Plan.")),
        ],
    };

    check(everything(), expected).await;
}

#[tokio::test]
async fn every_theme_and_permission_mode_is_passed_on_as_itself() {
    for (name, theme) in [
        ("dark", Theme::Dark),
        ("light", Theme::Light),
        ("system", Theme::System),
    ] {
        let expected = SettingsPatch {
            theme: Some(theme),
            ..SettingsPatch::default()
        };
        check(json!({ "theme": name }), expected).await;
    }
    for (name, mode) in [
        ("always_ask", PermissionMode::AlwaysAsk),
        ("allowlist", PermissionMode::Allowlist),
        ("never_ask", PermissionMode::NeverAsk),
    ] {
        let expected = SettingsPatch {
            permission_mode: Some(mode),
            ..SettingsPatch::default()
        };
        check(json!({ "permissionMode": name }), expected).await;
    }
}

#[tokio::test]
async fn the_ui_gets_the_settings_as_they_are_now() {
    let mut update_settings = MockUpdateSettingsUseCase::default();
    update_settings
        .expect_execute()
        .times(1)
        .returning(|_| Ok(UpdateSettingsUseCaseResponse { settings: settings() }));
    let app = app_with(update_settings);

    let response = update_settings_command(app.state(), request(json!({})))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"settings": SettingsResponse::from(settings())})
    );
}

#[tokio::test]
async fn a_model_that_is_not_a_key_or_an_endpoint_that_is_not_an_id_is_refused() {
    let app = app_with(MockUpdateSettingsUseCase::default());
    for (request, reason) in [
        (
            request(json!({"defaultModel": {"type": "set", "value": "nope"}})),
            "invalid value for model: expected `provider/model`, got `nope`",
        ),
        (
            request(
                json!({"customEndpoints": [{"id": "nope", "name": "Team", "baseUrl": "https://llm.dev/v1"}]}),
            ),
            "invalid endpoint id `nope`",
        ),
    ] {
        let error = update_settings_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut update_settings = MockUpdateSettingsUseCase::default();
    update_settings.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::InvalidInput,
            "settings.language: must be one of en, es",
        ))
    });
    let app = app_with(update_settings);

    let error = update_settings_command(app.state(), request(json!({})))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (
            IpcErrorKind::InvalidInput,
            "settings.language: must be one of en, es"
        )
    );
}
