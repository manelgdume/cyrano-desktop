use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::providers::MockTestProviderUseCase;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(test_provider: MockTestProviderUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(test_provider);
    app
}

fn request() -> TestProviderCommandRequest {
    TestProviderCommandRequest {
        provider_id: "openai".into(),
    }
}

#[tokio::test]
async fn it_tests_that_provider() {
    let mut test_provider = MockTestProviderUseCase::default();
    test_provider
        .expect_execute()
        .withf(|request| request.provider_id == "openai")
        .times(1)
        .returning(|_| Ok(()));
    let app = app_with(test_provider);

    let result = test_provider_command(app.state(), request()).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut test_provider = MockTestProviderUseCase::default();
    test_provider
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::InvalidInput, "the key was refused")));
    let app = app_with(test_provider);

    let error = test_provider_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "the key was refused")
    );
}
