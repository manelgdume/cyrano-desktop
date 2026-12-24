use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::GetWorkdirUseCaseResponse;
use cyrano_application::use_cases::git::MockGetWorkdirUseCase;
use cyrano_domain::entities::{ProjectId, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(get_workdir: MockGetWorkdirUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(get_workdir);
    app
}

fn request() -> GetWorkdirCommandRequest {
    GetWorkdirCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
    }
}

#[tokio::test]
async fn it_gives_the_folder_of_the_session_or_of_the_project() {
    for session_id in [TARGET.session_id, None] {
        let mut get_workdir = MockGetWorkdirUseCase::default();
        get_workdir
            .expect_execute()
            .withf(move |request| request.target == GitTarget { session_id, ..TARGET })
            .times(1)
            .returning(|_| {
                Ok(GetWorkdirUseCaseResponse {
                    dir: "C:/code/app".into(),
                })
            });
        let app = app_with(get_workdir);
        let request = GetWorkdirCommandRequest {
            session_id: session_id.map(|id| id.to_string()),
            ..request()
        };

        let response = get_workdir_command(app.state(), request).await.unwrap();

        assert_eq!(
            to_value(&response).unwrap(),
            json!({"dir": "C:/code/app"}),
            "{session_id:?}"
        );
    }
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockGetWorkdirUseCase::default());
    for (request, reason) in [
        (
            GetWorkdirCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            GetWorkdirCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = get_workdir_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut get_workdir = MockGetWorkdirUseCase::default();
    get_workdir
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "session not found")));
    let app = app_with(get_workdir);

    let error = get_workdir_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "session not found")
    );
}
