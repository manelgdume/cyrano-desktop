use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::CloneRepositoryUseCaseResponse;
use cyrano_application::use_cases::git::MockCloneRepositoryUseCase;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(clone_repository: MockCloneRepositoryUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(clone_repository);
    app
}

fn request() -> CloneRepositoryCommandRequest {
    CloneRepositoryCommandRequest {
        url: "https://git.dev/app.git".into(),
        parent: "C:/code".into(),
    }
}

#[tokio::test]
async fn it_clones_into_the_folder_and_gives_where_it_is() {
    let mut clone_repository = MockCloneRepositoryUseCase::default();
    clone_repository
        .expect_execute()
        .withf(|request| {
            (request.url.as_str(), request.parent.as_str()) == ("https://git.dev/app.git", "C:/code")
        })
        .times(1)
        .returning(|_| {
            Ok(CloneRepositoryUseCaseResponse {
                path: "C:/code/app".into(),
            })
        });
    let app = app_with(clone_repository);

    let response = clone_repository_command(app.state(), request()).await.unwrap();

    assert_eq!(to_value(&response).unwrap(), json!({"path": "C:/code/app"}));
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut clone_repository = MockCloneRepositoryUseCase::default();
    clone_repository.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Conflict,
            "`C:/code/app` already exists",
        ))
    });
    let app = app_with(clone_repository);

    let error = clone_repository_command(app.state(), request())
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "`C:/code/app` already exists")
    );
}
