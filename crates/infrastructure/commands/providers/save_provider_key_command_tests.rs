use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::providers::MockSaveProviderKeyUseCase;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(save_provider_key: MockSaveProviderKeyUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(save_provider_key);
    app
}

fn request() -> SaveProviderKeyCommandRequest {
    SaveProviderKeyCommandRequest {
        provider_id: "openai".into(),
        key: "sk-1".into(),
    }
}

#[tokio::test]
async fn it_saves_the_key_of_that_provider() {
    let mut save_provider_key = MockSaveProviderKeyUseCase::default();
    save_provider_key
        .expect_execute()
        .withf(|request| (request.provider_id.as_str(), request.key.as_str()) == ("openai", "sk-1"))
        .times(1)
        .returning(|_| Ok(()));
    let app = app_with(save_provider_key);

    let result = save_provider_key_command(app.state(), request()).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut save_provider_key = MockSaveProviderKeyUseCase::default();
    save_provider_key
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "the keychain is locked")));
    let app = app_with(save_provider_key);

    let error = save_provider_key_command(app.state(), request())
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the keychain is locked")
    );
}
