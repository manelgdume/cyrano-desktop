use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::plugins::MockTogglePluginUseCase;
use cyrano_domain::entities::PluginId;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const PLUGIN: PluginId = PluginId(Uuid::from_u128(1));

fn app_with(toggle_plugin: MockTogglePluginUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(toggle_plugin);
    app
}

fn request(plugin_id: &str, enabled: bool) -> TogglePluginCommandRequest {
    TogglePluginCommandRequest {
        plugin_id: plugin_id.into(),
        enabled,
    }
}

#[tokio::test]
async fn it_turns_the_plugin_on_or_off() {
    for enabled in [true, false] {
        let mut toggle_plugin = MockTogglePluginUseCase::default();
        toggle_plugin
            .expect_execute()
            .withf(move |request| *request == TogglePluginUseCaseRequest { id: PLUGIN, enabled })
            .times(1)
            .returning(|_| Ok(()));
        let app = app_with(toggle_plugin);

        let result = toggle_plugin_command(app.state(), request(&PLUGIN.to_string(), enabled)).await;

        assert!(result.is_ok(), "{enabled}");
    }
}

#[tokio::test]
async fn a_plugin_that_is_not_an_id_is_refused() {
    let app = app_with(MockTogglePluginUseCase::default());

    let error = toggle_plugin_command(app.state(), request("nope", true))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid plugin id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut toggle_plugin = MockTogglePluginUseCase::default();
    toggle_plugin
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "plugin not found")));
    let app = app_with(toggle_plugin);

    let error = toggle_plugin_command(app.state(), request(&PLUGIN.to_string(), true))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "plugin not found")
    );
}
