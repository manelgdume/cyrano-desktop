use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::RepoStatusResponse;
use cyrano_application::request::GitTarget;
use cyrano_application::response::UndoCommitUseCaseResponse;
use cyrano_application::use_cases::git::MockUndoCommitUseCase;
use cyrano_domain::entities::{ProjectId, RepoStatus, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(undo_commit: MockUndoCommitUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(undo_commit);
    app
}

fn request() -> UndoCommitCommandRequest {
    UndoCommitCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
    }
}

fn status() -> RepoStatus {
    RepoStatus {
        branch: Some("main".into()),
        ahead: 1,
        ..RepoStatus::default()
    }
}

#[tokio::test]
async fn the_ui_gets_the_message_of_the_commit_and_the_status() {
    let mut undo_commit = MockUndoCommitUseCase::default();
    undo_commit
        .expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(UndoCommitUseCaseResponse {
                message: "Fix login".into(),
                status: status(),
            })
        });
    let app = app_with(undo_commit);

    let response = undo_commit_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"message": "Fix login", "status": RepoStatusResponse::from(status())})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockUndoCommitUseCase::default());
    for (request, reason) in [
        (
            UndoCommitCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            UndoCommitCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = undo_commit_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut undo_commit = MockUndoCommitUseCase::default();
    undo_commit.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Conflict,
            "the commit is already pushed",
        ))
    });
    let app = app_with(undo_commit);

    let error = undo_commit_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "the commit is already pushed")
    );
}
