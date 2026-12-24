use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::RepoStatusResponse;
use cyrano_application::request::GitTarget;
use cyrano_application::response::ChangeBranchUseCaseResponse;
use cyrano_application::use_cases::git::MockChangeBranchUseCase;
use cyrano_domain::entities::{ProjectId, RepoStatus, SessionId};
use cyrano_domain::value_objects::BranchAction;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(change_branch: MockChangeBranchUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(change_branch);
    app
}

/// With the action as the UI writes it.
fn request(action: Value) -> ChangeBranchCommandRequest {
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
        (
            json!({"type": "merge", "branch": "dev"}),
            BranchAction::Merge { branch: "dev".into() },
        ),
        (
            json!({"type": "rebase", "onto": "main"}),
            BranchAction::Rebase { onto: "main".into() },
        ),
        (
            json!({"type": "rename", "name": "login"}),
            BranchAction::Rename { name: "login".into() },
        ),
        (
            json!({"type": "delete", "branch": "dev", "force": true}),
            BranchAction::Delete {
                branch: "dev".into(),
                force: true,
            },
        ),
        (
            json!({"type": "delete_remote", "branch": "origin/dev"}),
            BranchAction::DeleteRemote {
                branch: "origin/dev".into(),
            },
        ),
    ] {
        let mut change_branch = MockChangeBranchUseCase::default();
        change_branch
            .expect_execute()
            .withf(move |request| request.target == TARGET && request.action == expected)
            .times(1)
            .returning(|_| {
                Ok(ChangeBranchUseCaseResponse {
                    status: status(),
                    kept: true,
                })
            });
        let app = app_with(change_branch);

        let result = change_branch_command(app.state(), request(action.clone())).await;

        assert!(result.is_ok(), "{action}");
    }
}

#[tokio::test]
async fn the_ui_gets_the_status_and_whether_the_branch_was_kept() {
    let mut change_branch = MockChangeBranchUseCase::default();
    change_branch.expect_execute().times(1).returning(|_| {
        Ok(ChangeBranchUseCaseResponse {
            status: status(),
            kept: true,
        })
    });
    let app = app_with(change_branch);

    let response = change_branch_command(app.state(), request(json!({"type": "merge", "branch": "dev"})))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"status": RepoStatusResponse::from(status()), "kept": true})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockChangeBranchUseCase::default());
    for (request, reason) in [
        (
            ChangeBranchCommandRequest {
                project_id: "nope".into(),
                ..request(json!({"type": "merge", "branch": "dev"}))
            },
            "invalid project id `nope`",
        ),
        (
            ChangeBranchCommandRequest {
                session_id: Some("nope".into()),
                ..request(json!({"type": "merge", "branch": "dev"}))
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = change_branch_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut change_branch = MockChangeBranchUseCase::default();
    change_branch.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Conflict,
            "the branch is checked out in a worktree",
        ))
    });
    let app = app_with(change_branch);

    let error = change_branch_command(app.state(), request(json!({"type": "merge", "branch": "dev"})))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "the branch is checked out in a worktree")
    );
}
