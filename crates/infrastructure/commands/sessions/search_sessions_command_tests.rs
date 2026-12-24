use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::SessionOverviewResponse;
use cyrano_application::response::SearchSessionsUseCaseResponse;
use cyrano_application::use_cases::sessions::MockSearchSessionsUseCase;
use cyrano_domain::entities::{ProjectId, Session, SessionId, SessionOverview};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));

fn app_with(search_sessions: MockSearchSessionsUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(search_sessions);
    app
}

fn request() -> SearchSessionsCommandRequest {
    SearchSessionsCommandRequest {
        query: "login".into(),
    }
}

fn session() -> SessionOverview {
    SessionOverview {
        session: Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH),
        last_run: None,
    }
}

#[tokio::test]
async fn the_ui_gets_the_sessions_that_match() {
    let mut search_sessions = MockSearchSessionsUseCase::default();
    search_sessions
        .expect_execute()
        .withf(|request| request.query == "login")
        .times(1)
        .returning(|_| {
            Ok(SearchSessionsUseCaseResponse {
                sessions: vec![session()],
            })
        });
    let app = app_with(search_sessions);

    let response = search_sessions_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"sessions": [SessionOverviewResponse::from(session())]})
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut search_sessions = MockSearchSessionsUseCase::default();
    search_sessions
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "the database is locked")));
    let app = app_with(search_sessions);

    let error = search_sessions_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the database is locked")
    );
}
