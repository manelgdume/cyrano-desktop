use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::plugins::MockRestartPluginUseCase;
use cyrano_domain::entities::PluginId;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const PLUGIN: PluginId = PluginId(Uuid::from_u128(1));

fn app_with(restart_plugin: MockRestartPluginUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(restart_plugin);
    app
}

fn request(plugin_id: &str) -> RestartPluginCommandRequest {
    RestartPluginCommandRequest {
        plugin_id: plugin_id.into(),
    }
}

#[tokio::test]
async fn it_restarts_the_plugin_with_that_id() {
    let mut restart_plugin = MockRestartPluginUseCase::default();
    restart_plugin
        .expect_execute()
        .withf(|request| request.id == PLUGIN)
        .times(1)
        .returning(|_| Ok(()));
    let app = app_with(restart_plugin);

    let result = restart_plugin_command(app.state(), request(&PLUGIN.to_string())).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockRestartPluginUseCase::default());

    let error = restart_plugin_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid plugin id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut restart_plugin = MockRestartPluginUseCase::default();
    restart_plugin
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "plugin not found")));
    let app = app_with(restart_plugin);

    let error = restart_plugin_command(app.state(), request(&PLUGIN.to_string()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "plugin not found")
    );
}
