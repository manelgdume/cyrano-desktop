use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::RepoStatusResponse;
use cyrano_application::request::GitTarget;
use cyrano_application::response::ChangeFilesUseCaseResponse;
use cyrano_application::use_cases::git::MockChangeFilesUseCase;
use cyrano_domain::entities::{ProjectId, RepoStatus, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(change_files: MockChangeFilesUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(change_files);
    app
}

/// With the action as the UI writes it.
fn request(action: Value) -> ChangeFilesCommandRequest {
    from_value(json!({
        "projectId": TARGET.project_id,
        "sessionId": TARGET.session_id,
        "action": action,
        "paths": ["a.rs", "b.rs"],
    }))
    .unwrap()
}

fn status() -> RepoStatus {
    RepoStatus {
        branch: Some("main".into()),
        ahead: 1,
        ..RepoStatus::default()
    }
}

#[tokio::test]
async fn every_action_is_passed_on_with_its_files() {
    for (action, expected) in [
        (json!("stage"), StageAction::Stage),
        (json!("unstage"), StageAction::Unstage),
        (json!("discard"), StageAction::Discard),
    ] {
        let mut change_files = MockChangeFilesUseCase::default();
        change_files
            .expect_execute()
            .withf(move |request| {
                request.target == TARGET && request.action == expected && request.paths == ["a.rs", "b.rs"]
            })
            .times(1)
            .returning(|_| Ok(ChangeFilesUseCaseResponse { status: status() }));
        let app = app_with(change_files);

        let result = change_files_command(app.state(), request(action.clone())).await;

        assert!(result.is_ok(), "{action}");
    }
}

#[tokio::test]
async fn the_ui_gets_the_status_after_the_change() {
    let mut change_files = MockChangeFilesUseCase::default();
    change_files
        .expect_execute()
        .times(1)
        .returning(|_| Ok(ChangeFilesUseCaseResponse { status: status() }));
    let app = app_with(change_files);

    let response = change_files_command(app.state(), request(json!("stage")))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"status": RepoStatusResponse::from(status())})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockChangeFilesUseCase::default());
    for (request, reason) in [
        (
            ChangeFilesCommandRequest {
                project_id: "nope".into(),
                ..request(json!("stage"))
            },
            "invalid project id `nope`",
        ),
        (
            ChangeFilesCommandRequest {
                session_id: Some("nope".into()),
                ..request(json!("stage"))
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = change_files_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut change_files = MockChangeFilesUseCase::default();
    change_files.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Unavailable,
            "git failed: index.lock exists",
        ))
    });
    let app = app_with(change_files);

    let error = change_files_command(app.state(), request(json!("stage")))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "git failed: index.lock exists")
    );
}
