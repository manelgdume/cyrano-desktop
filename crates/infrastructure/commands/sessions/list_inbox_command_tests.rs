use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::SessionOverviewResponse;
use cyrano_application::response::ListInboxUseCaseResponse;
use cyrano_application::use_cases::sessions::MockListInboxUseCase;
use cyrano_domain::entities::{ProjectId, Session, SessionId, SessionOverview};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));

fn app_with(list_inbox: MockListInboxUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_inbox);
    app
}

fn session() -> SessionOverview {
    SessionOverview {
        session: Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH),
        last_run: None,
    }
}

#[tokio::test]
async fn the_ui_gets_the_sessions_that_wait_for_the_user() {
    let mut list_inbox = MockListInboxUseCase::default();
    list_inbox.expect_execute().times(1).returning(|| {
        Ok(ListInboxUseCaseResponse {
            sessions: vec![session()],
        })
    });
    let app = app_with(list_inbox);

    let response = list_inbox_command(app.state()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"sessions": [SessionOverviewResponse::from(session())]})
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_inbox = MockListInboxUseCase::default();
    list_inbox
        .expect_execute()
        .times(1)
        .returning(|| Err(DomainError::new(ErrorKind::Unavailable, "the database is locked")));
    let app = app_with(list_inbox);

    let error = list_inbox_command(app.state()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the database is locked")
    );
}
