use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::GetSettingsUseCaseResponse;
use cyrano_application::use_cases::settings::MockGetSettingsUseCase;
use cyrano_domain::entities::{
    AgentModeSettings, AgentModesSettings, CustomEndpoint, CustomEndpointId, LocalServer, Settings,
};
use cyrano_domain::value_objects::{Effort, ModelRef, PermissionMode, Theme};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const ENDPOINT: CustomEndpointId = CustomEndpointId(Uuid::from_u128(1));

fn app_with(get_settings: MockGetSettingsUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(get_settings);
    app
}

fn settings() -> Settings {
    let prompt = |prompt: &str| AgentModeSettings {
        prompt: Some(prompt.into()),
    };
    Settings {
        profile_name: Some("Ada".into()),
        theme: Theme::Light,
        language: "es".into(),
        permission_mode: PermissionMode::NeverAsk,
        max_parallel_agents: 3,
        worktree_per_agent: false,
        default_model: Some(ModelRef::new("anthropic", "claude-opus-5-5")),
        effort: Effort::Low,
        hidden_models: vec!["openai/gpt-5".into()],
        local_servers: vec![LocalServer {
            id: "ollama".into(),
            label: "Ollama".into(),
            base_url: "http://localhost:11434/v1".into(),
            enabled: true,
        }],
        custom_endpoints: vec![CustomEndpoint {
            id: ENDPOINT,
            name: "Team".into(),
            base_url: "https://llm.dev/v1".into(),
        }],
        agent_modes: AgentModesSettings {
            ask: prompt("Answer."),
            agent: AgentModeSettings::default(),
            plan: prompt("Plan."),
        },
    }
}

#[tokio::test]
async fn the_ui_gets_every_setting() {
    let mut get_settings = MockGetSettingsUseCase::default();
    get_settings
        .expect_execute()
        .times(1)
        .returning(|| Ok(GetSettingsUseCaseResponse { settings: settings() }));
    let app = app_with(get_settings);

    let response = get_settings_command(app.state()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"settings": {
            "profileName": "Ada",
            "theme": "light",
            "language": "es",
            "permissionMode": "never_ask",
            "maxParallelAgents": 3,
            "worktreePerAgent": false,
            "defaultModel": "anthropic/claude-opus-5-5",
            "effort": "low",
            "hiddenModels": ["openai/gpt-5"],
            "localServers": [{
                "id": "ollama",
                "label": "Ollama",
                "baseUrl": "http://localhost:11434/v1",
                "enabled": true,
            }],
            "customEndpoints": [{"id": ENDPOINT, "name": "Team", "baseUrl": "https://llm.dev/v1"}],
            "agentModes": {
                "ask": {"prompt": "Answer."},
                "agent": {"prompt": null},
                "plan": {"prompt": "Plan."},
            },
        }})
    );
}

#[tokio::test]
async fn every_theme_has_its_own_name() {
    for (theme, expected) in [
        (Theme::Dark, "dark"),
        (Theme::Light, "light"),
        (Theme::System, "system"),
    ] {
        let mut get_settings = MockGetSettingsUseCase::default();
        get_settings.expect_execute().times(1).returning(move || {
            Ok(GetSettingsUseCaseResponse {
                settings: Settings { theme, ..settings() },
            })
        });
        let app = app_with(get_settings);

        let response = get_settings_command(app.state()).await.unwrap();

        assert_eq!(to_value(&response).unwrap()["settings"]["theme"], expected);
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut get_settings = MockGetSettingsUseCase::default();
    get_settings
        .expect_execute()
        .times(1)
        .returning(|| Err(DomainError::new(ErrorKind::Unavailable, "the database is locked")));
    let app = app_with(get_settings);

    let error = get_settings_command(app.state()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the database is locked")
    );
}
