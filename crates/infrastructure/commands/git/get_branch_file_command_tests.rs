use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::GetBranchFileUseCaseResponse;
use cyrano_application::use_cases::git::MockGetBranchFileUseCase;
use cyrano_domain::entities::{BranchFile, ProjectId, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(get_branch_file: MockGetBranchFileUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(get_branch_file);
    app
}

fn request() -> GetBranchFileCommandRequest {
    GetBranchFileCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
        branch: "develop".into(),
        path: "src/main.rs".into(),
    }
}

#[tokio::test]
async fn the_ui_gets_the_text_of_the_file() {
    let mut get_branch_file = MockGetBranchFileUseCase::default();
    get_branch_file
        .expect_execute()
        .withf(|request| {
            request.target == TARGET && request.branch == "develop" && request.path == "src/main.rs"
        })
        .times(1)
        .returning(|_| {
            Ok(GetBranchFileUseCaseResponse {
                file: BranchFile {
                    text: Some("fn main() {}".into()),
                    binary: false,
                },
            })
        });
    let app = app_with(get_branch_file);

    let response = get_branch_file_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"text": "fn main() {}", "binary": false})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockGetBranchFileUseCase::default());
    for (request, reason) in [
        (
            GetBranchFileCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            GetBranchFileCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = get_branch_file_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut get_branch_file = MockGetBranchFileUseCase::default();
    get_branch_file
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "session not found")));
    let app = app_with(get_branch_file);

    let error = get_branch_file_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "session not found")
    );
}
