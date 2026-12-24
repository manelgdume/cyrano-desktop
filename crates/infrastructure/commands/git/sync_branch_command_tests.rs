use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::RepoStatusResponse;
use cyrano_application::request::GitTarget;
use cyrano_application::response::SyncBranchUseCaseResponse;
use cyrano_application::use_cases::git::MockSyncBranchUseCase;
use cyrano_domain::entities::{ProjectId, RepoStatus, SessionId};
use cyrano_domain::value_objects::SyncAction;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(sync_branch: MockSyncBranchUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(sync_branch);
    app
}

/// With the action as the UI writes it.
fn request(action: Value) -> SyncBranchCommandRequest {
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
        (json!({"type": "fetch"}), SyncAction::Fetch),
        (json!({"type": "fetch_prune"}), SyncAction::FetchPrune),
        (json!({"type": "fetch_all"}), SyncAction::FetchAll),
        (json!({"type": "pull"}), SyncAction::Pull),
        (json!({"type": "pull_rebase"}), SyncAction::PullRebase),
        (
            json!({"type": "pull_from", "branch": "origin/dev"}),
            SyncAction::PullFrom {
                branch: "origin/dev".into(),
            },
        ),
        (json!({"type": "push"}), SyncAction::Push),
        (json!({"type": "force_push"}), SyncAction::ForcePush),
        (json!({"type": "sync"}), SyncAction::Sync),
        (
            json!({"type": "push_to", "remote": "fork"}),
            SyncAction::PushTo {
                remote: "fork".into(),
            },
        ),
    ] {
        let mut sync_branch = MockSyncBranchUseCase::default();
        sync_branch
            .expect_execute()
            .withf(move |request| request.target == TARGET && request.action == expected)
            .times(1)
            .returning(|_| Ok(SyncBranchUseCaseResponse { status: status() }));
        let app = app_with(sync_branch);

        let result = sync_branch_command(app.state(), request(action.clone())).await;

        assert!(result.is_ok(), "{action}");
    }
}

#[tokio::test]
async fn the_ui_gets_the_status_after_it() {
    let mut sync_branch = MockSyncBranchUseCase::default();
    sync_branch
        .expect_execute()
        .times(1)
        .returning(|_| Ok(SyncBranchUseCaseResponse { status: status() }));
    let app = app_with(sync_branch);

    let response = sync_branch_command(app.state(), request(json!({"type": "sync"})))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"status": RepoStatusResponse::from(status())})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockSyncBranchUseCase::default());
    for (request, reason) in [
        (
            SyncBranchCommandRequest {
                project_id: "nope".into(),
                ..request(json!({"type": "sync"}))
            },
            "invalid project id `nope`",
        ),
        (
            SyncBranchCommandRequest {
                session_id: Some("nope".into()),
                ..request(json!({"type": "sync"}))
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = sync_branch_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut sync_branch = MockSyncBranchUseCase::default();
    sync_branch
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "git failed: no network")));
    let app = app_with(sync_branch);

    let error = sync_branch_command(app.state(), request(json!({"type": "sync"})))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "git failed: no network")
    );
}
