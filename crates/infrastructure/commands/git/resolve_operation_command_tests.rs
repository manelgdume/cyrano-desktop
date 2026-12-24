use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::RepoStatusResponse;
use cyrano_application::request::GitTarget;
use cyrano_application::response::ResolveOperationUseCaseResponse;
use cyrano_application::use_cases::git::MockResolveOperationUseCase;
use cyrano_domain::entities::{ProjectId, RepoStatus, SessionId};
use cyrano_domain::value_objects::OperationAction;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(resolve_operation: MockResolveOperationUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(resolve_operation);
    app
}

/// With the action as the UI writes it.
fn request(action: Value) -> ResolveOperationCommandRequest {
    from_value(json!({
        "projectId": TARGET.project_id,
        "sessionId": TARGET.session_id,
        "action": action,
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
async fn every_action_is_passed_on_to_the_use_case() {
    for (action, expected) in [
        (json!("continue"), OperationAction::Continue),
        (json!("abort"), OperationAction::Abort),
    ] {
        let mut resolve_operation = MockResolveOperationUseCase::default();
        resolve_operation
            .expect_execute()
            .withf(move |request| request.target == TARGET && request.action == expected)
            .times(1)
            .returning(|_| Ok(ResolveOperationUseCaseResponse { status: status() }));
        let app = app_with(resolve_operation);

        let result = resolve_operation_command(app.state(), request(action.clone())).await;

        assert!(result.is_ok(), "{action}");
    }
}

#[tokio::test]
async fn the_ui_gets_the_status_after_it() {
    let mut resolve_operation = MockResolveOperationUseCase::default();
    resolve_operation
        .expect_execute()
        .times(1)
        .returning(|_| Ok(ResolveOperationUseCaseResponse { status: status() }));
    let app = app_with(resolve_operation);

    let response = resolve_operation_command(app.state(), request(json!("abort")))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"status": RepoStatusResponse::from(status())})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockResolveOperationUseCase::default());
    for (request, reason) in [
        (
            ResolveOperationCommandRequest {
                project_id: "nope".into(),
                ..request(json!("abort"))
            },
            "invalid project id `nope`",
        ),
        (
            ResolveOperationCommandRequest {
                session_id: Some("nope".into()),
                ..request(json!("abort"))
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = resolve_operation_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut resolve_operation = MockResolveOperationUseCase::default();
    resolve_operation
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Conflict, "there are conflicts left")));
    let app = app_with(resolve_operation);

    let error = resolve_operation_command(app.state(), request(json!("abort")))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "there are conflicts left")
    );
}
