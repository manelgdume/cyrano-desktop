use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::GetChangesUseCaseResponse;
use cyrano_application::use_cases::git::MockGetChangesUseCase;
use cyrano_domain::entities::{FileChange, ProjectId, RepoStatus, SessionId};
use cyrano_domain::value_objects::{ChangeKind, RepoOperation};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(get_changes: MockGetChangesUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(get_changes);
    app
}

fn request() -> GetChangesCommandRequest {
    GetChangesCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
    }
}

fn status() -> RepoStatus {
    RepoStatus {
        branch: Some("main".into()),
        upstream: Some("origin/main".into()),
        ahead: 1,
        behind: 2,
        changes: vec![FileChange {
            path: "src/main.rs".into(),
            kind: ChangeKind::Modified,
            staged: true,
            added: 3,
            removed: 4,
        }],
        operation: Some(RepoOperation::CherryPick),
    }
}

#[tokio::test]
async fn the_ui_gets_the_status_of_the_sessions_worktree() {
    let mut get_changes = MockGetChangesUseCase::default();
    get_changes
        .expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(GetChangesUseCaseResponse {
                status: Some(status()),
            })
        });
    let app = app_with(get_changes);

    let response = get_changes_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"status": {
            "branch": "main",
            "upstream": "origin/main",
            "ahead": 1,
            "behind": 2,
            "changes": [{"path": "src/main.rs", "kind": "M", "staged": true, "added": 3, "removed": 4}],
            "operation": "cherry_pick",
        }})
    );
}

#[tokio::test]
async fn without_a_session_it_reads_the_project_which_may_not_be_a_repository() {
    let mut get_changes = MockGetChangesUseCase::default();
    get_changes
        .expect_execute()
        .withf(|request| {
            request.target
                == (GitTarget {
                    session_id: None,
                    ..TARGET
                })
        })
        .times(1)
        .returning(|_| Ok(GetChangesUseCaseResponse { status: None }));
    let app = app_with(get_changes);

    let response = get_changes_command(
        app.state(),
        GetChangesCommandRequest {
            session_id: None,
            ..request()
        },
    )
    .await
    .unwrap();

    assert_eq!(to_value(&response).unwrap(), json!({"status": null}));
}

#[tokio::test]
async fn an_operation_half_way_has_its_own_name() {
    for (operation, expected) in [
        (RepoOperation::Merge, "merge"),
        (RepoOperation::Rebase, "rebase"),
        (RepoOperation::CherryPick, "cherry_pick"),
        (RepoOperation::Revert, "revert"),
    ] {
        let mut get_changes = MockGetChangesUseCase::default();
        get_changes.expect_execute().times(1).returning(move |_| {
            let status = RepoStatus {
                operation: Some(operation),
                ..status()
            };
            Ok(GetChangesUseCaseResponse { status: Some(status) })
        });
        let app = app_with(get_changes);

        let response = get_changes_command(app.state(), request()).await.unwrap();

        assert_eq!(to_value(&response).unwrap()["status"]["operation"], expected);
    }
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockGetChangesUseCase::default());
    for (request, reason) in [
        (
            GetChangesCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            GetChangesCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = get_changes_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut get_changes = MockGetChangesUseCase::default();
    get_changes
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "session not found")));
    let app = app_with(get_changes);

    let error = get_changes_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "session not found")
    );
}
