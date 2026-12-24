use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::{ListWorktreesUseCaseResponse, RepoWorktree};
use cyrano_application::use_cases::git::MockListWorktreesUseCase;
use cyrano_domain::entities::{ProjectId, SessionId, Worktree};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(list_worktrees: MockListWorktreesUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_worktrees);
    app
}

fn request() -> ListWorktreesCommandRequest {
    ListWorktreesCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
    }
}

#[tokio::test]
async fn the_ui_gets_the_worktrees_and_whose_each_is() {
    let mut list_worktrees = MockListWorktreesUseCase::default();
    list_worktrees
        .expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(ListWorktreesUseCaseResponse {
                worktrees: vec![
                    RepoWorktree {
                        worktree: Worktree {
                            path: "C:/code/app".into(),
                            branch: None,
                            main: true,
                        },
                        session_id: None,
                    },
                    RepoWorktree {
                        worktree: Worktree {
                            path: "C:/code/fix".into(),
                            branch: Some("fix".into()),
                            main: false,
                        },
                        session_id: TARGET.session_id,
                    },
                ],
            })
        });
    let app = app_with(list_worktrees);

    let response = list_worktrees_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"worktrees": [
            {"path": "C:/code/app", "branch": null, "main": true, "sessionId": null},
            {"path": "C:/code/fix", "branch": "fix", "main": false, "sessionId": TARGET.session_id},
        ]})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockListWorktreesUseCase::default());
    for (request, reason) in [
        (
            ListWorktreesCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            ListWorktreesCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = list_worktrees_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_worktrees = MockListWorktreesUseCase::default();
    list_worktrees.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Unavailable,
            "git failed: not a git repository",
        ))
    });
    let app = app_with(list_worktrees);

    let error = list_worktrees_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "git failed: not a git repository")
    );
}
