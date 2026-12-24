use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::GetFileViewUseCaseResponse;
use cyrano_application::use_cases::git::MockGetFileViewUseCase;
use cyrano_domain::entities::{DiffLine, FileDiff, FileVersions, Hunk, ProjectId, SessionId};
use cyrano_domain::value_objects::LineKind;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(get_file_view: MockGetFileViewUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(get_file_view);
    app
}

fn request() -> GetFileViewCommandRequest {
    GetFileViewCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
        path: "src/main.rs".into(),
    }
}

/// A change of one line, with a line around it.
fn staged() -> FileDiff {
    let line = |kind, old_line, new_line, text: &str| DiffLine {
        kind,
        old_line,
        new_line,
        text: text.into(),
    };
    FileDiff {
        added: 1,
        removed: 2,
        hunks: vec![Hunk {
            header: "@@ -1,2 +1,2 @@".into(),
            lines: vec![
                line(LineKind::Context, Some(1), Some(1), "a"),
                line(LineKind::Removed, Some(2), None, "b"),
                line(LineKind::Added, None, Some(2), "c"),
            ],
        }],
    }
}

fn view() -> GetFileViewUseCaseResponse {
    GetFileViewUseCaseResponse {
        path: "src/main.rs".into(),
        versions: FileVersions {
            head: Some("a\nb".into()),
            index: Some("a\nc".into()),
            worktree: None,
            binary: true,
        },
        staged: staged(),
        unstaged: FileDiff::default(),
    }
}

#[tokio::test]
async fn the_ui_gets_every_version_of_the_file_and_its_changes() {
    let mut get_file_view = MockGetFileViewUseCase::default();
    get_file_view
        .expect_execute()
        .withf(|request| request.target == TARGET && request.path == "src/main.rs")
        .times(1)
        .returning(|_| Ok(view()));
    let app = app_with(get_file_view);

    let response = get_file_view_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({
            "path": "src/main.rs",
            "head": "a\nb",
            "index": "a\nc",
            "worktree": null,
            "binary": true,
            "staged": {
                "added": 1,
                "removed": 2,
                "hunks": [{
                    "header": "@@ -1,2 +1,2 @@",
                    "lines": [
                        {"kind": "context", "oldLine": 1, "newLine": 1, "text": "a"},
                        {"kind": "removed", "oldLine": 2, "newLine": null, "text": "b"},
                        {"kind": "added", "oldLine": null, "newLine": 2, "text": "c"},
                    ],
                }],
            },
            "unstaged": {"added": 0, "removed": 0, "hunks": []},
        })
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockGetFileViewUseCase::default());
    for (request, reason) in [
        (
            GetFileViewCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            GetFileViewCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = get_file_view_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut get_file_view = MockGetFileViewUseCase::default();
    get_file_view.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::InvalidInput,
            "the path leaves the project",
        ))
    });
    let app = app_with(get_file_view);

    let error = get_file_view_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "the path leaves the project")
    );
}
