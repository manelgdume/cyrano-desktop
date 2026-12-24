use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::GetAppInfoUseCaseResponse;
use cyrano_application::use_cases::system::MockGetAppInfoUseCase;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(get_app_info: MockGetAppInfoUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(get_app_info);
    app
}

#[test]
fn the_ui_gets_what_is_running() {
    let mut get_app_info = MockGetAppInfoUseCase::default();
    get_app_info.expect_execute().times(1).returning(|| {
        Ok(GetAppInfoUseCaseResponse {
            name: "Cyrano".into(),
            version: "1.2.3".into(),
            license: "MIT".into(),
        })
    });
    let app = app_with(get_app_info);

    let response = get_app_info_command(app.state()).unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"name": "Cyrano", "version": "1.2.3", "license": "MIT"})
    );
}

#[test]
fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut get_app_info = MockGetAppInfoUseCase::default();
    get_app_info
        .expect_execute()
        .times(1)
        .returning(|| Err(DomainError::new(ErrorKind::Unavailable, "the version is unknown")));
    let app = app_with(get_app_info);

    let error = get_app_info_command(app.state()).unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the version is unknown")
    );
}
