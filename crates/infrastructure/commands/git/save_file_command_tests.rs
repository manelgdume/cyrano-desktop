use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::use_cases::git::MockSaveFileUseCase;
use cyrano_domain::entities::{ProjectId, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(save_file: MockSaveFileUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(save_file);
    app
}

fn request() -> SaveFileCommandRequest {
    SaveFileCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
        path: "src/main.rs".into(),
        content: "fn main() {}".into(),
    }
}

#[tokio::test]
async fn it_writes_the_file_with_that_content() {
    let mut save_file = MockSaveFileUseCase::default();
    save_file
        .expect_execute()
        .withf(|request| {
            request.target == TARGET && request.path == "src/main.rs" && request.content == "fn main() {}"
        })
        .times(1)
        .returning(|_| Ok(()));
    let app = app_with(save_file);

    let result = save_file_command(app.state(), request()).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockSaveFileUseCase::default());
    for (request, reason) in [
        (
            SaveFileCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            SaveFileCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = save_file_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut save_file = MockSaveFileUseCase::default();
    save_file.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::InvalidInput,
            "the path leaves the project",
        ))
    });
    let app = app_with(save_file);

    let error = save_file_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "the path leaves the project")
    );
}
