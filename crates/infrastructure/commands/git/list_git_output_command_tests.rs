use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::ListGitOutputUseCaseResponse;
use cyrano_application::use_cases::git::MockListGitOutputUseCase;
use cyrano_domain::entities::GitRecord;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;

fn app_with(list_git_output: MockListGitOutputUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_git_output);
    app
}

#[tokio::test]
async fn the_ui_gets_what_git_ran_and_answered() {
    let mut list_git_output = MockListGitOutputUseCase::default();
    list_git_output.expect_execute().times(1).returning(|| {
        Ok(ListGitOutputUseCaseResponse {
            records: vec![GitRecord {
                time: OffsetDateTime::UNIX_EPOCH,
                dir: "C:/code/app".into(),
                command: "git push".into(),
                ok: false,
                duration_ms: 120,
                output: "no remote".into(),
            }],
        })
    });
    let app = app_with(list_git_output);

    let response = list_git_output_command(app.state()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"records": [{
            "time": "1970-01-01T00:00:00Z",
            "dir": "C:/code/app",
            "command": "git push",
            "ok": false,
            "durationMs": 120,
            "output": "no remote",
        }]})
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_git_output = MockListGitOutputUseCase::default();
    list_git_output
        .expect_execute()
        .times(1)
        .returning(|| Err(DomainError::new(ErrorKind::Unavailable, "the log cannot be read")));
    let app = app_with(list_git_output);

    let error = list_git_output_command(app.state()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the log cannot be read")
    );
}
