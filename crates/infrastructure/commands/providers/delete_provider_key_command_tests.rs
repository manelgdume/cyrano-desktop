use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::providers::MockDeleteProviderKeyUseCase;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(delete_provider_key: MockDeleteProviderKeyUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(delete_provider_key);
    app
}

fn request() -> DeleteProviderKeyCommandRequest {
    DeleteProviderKeyCommandRequest {
        provider_id: "openai".into(),
    }
}

#[tokio::test]
async fn it_deletes_the_key_of_that_provider() {
    let mut delete_provider_key = MockDeleteProviderKeyUseCase::default();
    delete_provider_key
        .expect_execute()
        .withf(|request| request.provider_id == "openai")
        .times(1)
        .returning(|_| Ok(()));
    let app = app_with(delete_provider_key);

    let result = delete_provider_key_command(app.state(), request()).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut delete_provider_key = MockDeleteProviderKeyUseCase::default();
    delete_provider_key
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "the keychain is locked")));
    let app = app_with(delete_provider_key);

    let error = delete_provider_key_command(app.state(), request())
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the keychain is locked")
    );
}
