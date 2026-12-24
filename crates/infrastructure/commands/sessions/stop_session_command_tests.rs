use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::StopSessionUseCaseResponse;
use cyrano_application::use_cases::sessions::MockStopSessionUseCase;
use cyrano_domain::entities::SessionId;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));

fn app_with(stop_session: MockStopSessionUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(stop_session);
    app
}

fn request(session_id: &str) -> StopSessionCommandRequest {
    StopSessionCommandRequest {
        session_id: session_id.into(),
    }
}

#[tokio::test]
async fn it_stops_the_session_and_says_whether_it_was_working() {
    for stopped in [true, false] {
        let mut stop_session = MockStopSessionUseCase::default();
        stop_session
            .expect_execute()
            .withf(|request| request.session_id == SESSION)
            .times(1)
            .returning(move |_| Ok(StopSessionUseCaseResponse { stopped }));
        let app = app_with(stop_session);

        let response = stop_session_command(app.state(), request(&SESSION.to_string()))
            .await
            .unwrap();

        assert_eq!(to_value(&response).unwrap(), json!({ "stopped": stopped }));
    }
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockStopSessionUseCase::default());

    let error = stop_session_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid session id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut stop_session = MockStopSessionUseCase::default();
    stop_session
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "the database is locked")));
    let app = app_with(stop_session);

    let error = stop_session_command(app.state(), request(&SESSION.to_string()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the database is locked")
    );
}
