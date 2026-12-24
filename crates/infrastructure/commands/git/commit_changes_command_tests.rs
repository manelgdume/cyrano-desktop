use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::CommitResponse;
use cyrano_application::request::GitTarget;
use cyrano_application::response::CommitChangesUseCaseResponse;
use cyrano_application::use_cases::git::MockCommitChangesUseCase;
use cyrano_domain::entities::{Commit, ProjectId, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(commit_changes: MockCommitChangesUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(commit_changes);
    app
}

fn request() -> CommitChangesCommandRequest {
    CommitChangesCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
        message: "Fix login".into(),
        all: false,
        amend: false,
        signoff: false,
        push: false,
    }
}

/// The commit git answers with, and why it could not be pushed.
fn made() -> CommitChangesUseCaseResponse {
    CommitChangesUseCaseResponse {
        commit: Commit {
            id: "0a1b2c3d4e".into(),
            summary: "Fix login".into(),
            author: "Ada".into(),
            time: OffsetDateTime::UNIX_EPOCH,
            parents: Vec::new(),
            refs: Vec::new(),
        },
        push_error: Some("no remote".into()),
    }
}

fn with_options([all, amend, signoff, push]: [bool; 4]) -> CommitChangesCommandRequest {
    CommitChangesCommandRequest {
        all,
        amend,
        signoff,
        push,
        ..request()
    }
}

#[tokio::test]
async fn it_commits_and_gives_the_commit_and_why_it_was_not_pushed() {
    let mut commit_changes = MockCommitChangesUseCase::default();
    commit_changes
        .expect_execute()
        .withf(|request| request.target == TARGET && request.message == "Fix login")
        .times(1)
        .returning(|_| Ok(made()));
    let app = app_with(commit_changes);

    let response = commit_changes_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"commit": CommitResponse::from(made().commit), "pushError": "no remote"})
    );
}

#[tokio::test]
async fn each_option_is_passed_on_as_itself() {
    for options in [
        [true, false, false, false],
        [false, true, false, false],
        [false, false, true, false],
        [false, false, false, true],
    ] {
        let mut commit_changes = MockCommitChangesUseCase::default();
        commit_changes
            .expect_execute()
            .withf(move |request| [request.all, request.amend, request.signoff, request.push] == options)
            .times(1)
            .returning(|_| Ok(made()));
        let app = app_with(commit_changes);

        let result = commit_changes_command(app.state(), with_options(options)).await;

        assert!(result.is_ok(), "{options:?}");
    }
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockCommitChangesUseCase::default());
    for (request, reason) in [
        (
            CommitChangesCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            CommitChangesCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = commit_changes_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut commit_changes = MockCommitChangesUseCase::default();
    commit_changes.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::InvalidInput,
            "there is nothing to commit",
        ))
    });
    let app = app_with(commit_changes);

    let error = commit_changes_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "there is nothing to commit")
    );
}
