use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::{ChangeWorktreeUseCaseResponse, RepoWorktree};
use cyrano_application::use_cases::git::MockChangeWorktreeUseCase;
use cyrano_domain::entities::{ProjectId, SessionId, Worktree};
use cyrano_domain::value_objects::WorktreeAction;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(change_worktree: MockChangeWorktreeUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(change_worktree);
    app
}

/// With the action as the UI writes it.
fn request(action: Value) -> ChangeWorktreeCommandRequest {
    from_value(json!({
        "projectId": TARGET.project_id,
        "sessionId": TARGET.session_id,
        "action": action,
    }))
    .unwrap()
}

fn changed() -> ChangeWorktreeUseCaseResponse {
    ChangeWorktreeUseCaseResponse {
        worktrees: vec![RepoWorktree {
            worktree: Worktree {
                path: "C:/code/app".into(),
                branch: None,
                main: true,
            },
            session_id: None,
        }],
        kept: true,
    }
}

#[tokio::test]
async fn every_action_is_passed_on_to_the_use_case() {
    for (action, expected) in [
        (
            json!({"type": "create", "path": "C:/code/fix", "branch": "fix"}),
            WorktreeAction::Create {
                path: "C:/code/fix".into(),
                branch: "fix".into(),
            },
        ),
        (
            json!({"type": "delete", "path": "C:/code/fix", "force": true}),
            WorktreeAction::Delete {
                path: "C:/code/fix".into(),
                force: true,
            },
        ),
    ] {
        let mut change_worktree = MockChangeWorktreeUseCase::default();
        change_worktree
            .expect_execute()
            .withf(move |request| request.target == TARGET && request.action == expected)
            .times(1)
            .returning(|_| Ok(changed()));
        let app = app_with(change_worktree);

        let result = change_worktree_command(app.state(), request(action.clone())).await;

        assert!(result.is_ok(), "{action}");
    }
}

#[tokio::test]
async fn the_ui_gets_the_worktrees_and_whether_it_was_kept() {
    let mut change_worktree = MockChangeWorktreeUseCase::default();
    change_worktree
        .expect_execute()
        .times(1)
        .returning(|_| Ok(changed()));
    let app = app_with(change_worktree);

    let response = change_worktree_command(
        app.state(),
        request(json!({"type": "delete", "path": "C:/code/fix", "force": false})),
    )
    .await
    .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({
            "worktrees": [{"path": "C:/code/app", "branch": null, "main": true, "sessionId": null}],
            "kept": true,
        })
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockChangeWorktreeUseCase::default());
    for (request, reason) in [
        (
            ChangeWorktreeCommandRequest {
                project_id: "nope".into(),
                ..request(json!({"type": "delete", "path": "C:/code/fix", "force": false}))
            },
            "invalid project id `nope`",
        ),
        (
            ChangeWorktreeCommandRequest {
                session_id: Some("nope".into()),
                ..request(json!({"type": "delete", "path": "C:/code/fix", "force": false}))
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = change_worktree_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut change_worktree = MockChangeWorktreeUseCase::default();
    change_worktree
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Conflict, "an agent is working there")));
    let app = app_with(change_worktree);

    let error = change_worktree_command(
        app.state(),
        request(json!({"type": "delete", "path": "C:/code/fix", "force": false})),
    )
    .await
    .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "an agent is working there")
    );
}
