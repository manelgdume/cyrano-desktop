use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::GetGraphUseCaseResponse;
use cyrano_application::use_cases::git::MockGetGraphUseCase;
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

fn app_with(get_graph: MockGetGraphUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(get_graph);
    app
}

fn request() -> GetGraphCommandRequest {
    GetGraphCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
        limit: 50,
    }
}

fn commit() -> Commit {
    Commit {
        id: "0a1b2c3d4e".into(),
        summary: "Fix login".into(),
        author: "Ada".into(),
        time: OffsetDateTime::UNIX_EPOCH,
        parents: vec!["f0".into()],
        refs: vec!["main".into()],
    }
}

#[tokio::test]
async fn the_ui_gets_as_many_commits_as_it_asks_for() {
    let mut get_graph = MockGetGraphUseCase::default();
    get_graph
        .expect_execute()
        .withf(|request| request.target == TARGET && request.limit == 50)
        .times(1)
        .returning(|_| {
            Ok(GetGraphUseCaseResponse {
                commits: vec![commit()],
            })
        });
    let app = app_with(get_graph);

    let response = get_graph_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"commits": [{
            "id": "0a1b2c3d4e",
            "shortId": "0a1b2c3",
            "summary": "Fix login",
            "author": "Ada",
            "time": "1970-01-01T00:00:00Z",
            "parents": ["f0"],
            "refs": ["main"],
        }]})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockGetGraphUseCase::default());
    for (request, reason) in [
        (
            GetGraphCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            GetGraphCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = get_graph_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut get_graph = MockGetGraphUseCase::default();
    get_graph.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Unavailable,
            "git failed: not a git repository",
        ))
    });
    let app = app_with(get_graph);

    let error = get_graph_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "git failed: not a git repository")
    );
}
