use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::ListTerminalsUseCaseResponse;
use cyrano_application::use_cases::terminals::MockListTerminalsUseCase;
use cyrano_domain::entities::{ProjectId, Terminal, TerminalId, TerminalState};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const TERMINAL: TerminalId = TerminalId(Uuid::from_u128(1));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));

fn app_with(list_terminals: MockListTerminalsUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_terminals);
    app
}

fn terminal() -> TerminalState {
    TerminalState {
        terminal: Terminal {
            id: TERMINAL,
            project_id: PROJECT,
            title: "Terminal 1".into(),
            branch: Some("agent/fix".into()),
            cwd: "/wt/a".into(),
            created_at: OffsetDateTime::UNIX_EPOCH,
        },
        is_open: true,
    }
}

#[tokio::test]
async fn the_ui_gets_each_terminal_and_whether_its_shell_is_running() {
    let mut list_terminals = MockListTerminalsUseCase::default();
    list_terminals.expect_execute().times(1).returning(|| {
        Ok(ListTerminalsUseCaseResponse {
            terminals: vec![terminal()],
        })
    });
    let app = app_with(list_terminals);

    let response = list_terminals_command(app.state()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"terminals": [{
            "id": TERMINAL,
            "projectId": PROJECT,
            "title": "Terminal 1",
            "branch": "agent/fix",
            "cwd": "/wt/a",
            "isOpen": true,
        }]})
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_terminals = MockListTerminalsUseCase::default();
    list_terminals
        .expect_execute()
        .times(1)
        .returning(|| Err(DomainError::new(ErrorKind::Unavailable, "the database is locked")));
    let app = app_with(list_terminals);

    let error = list_terminals_command(app.state()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the database is locked")
    );
}
