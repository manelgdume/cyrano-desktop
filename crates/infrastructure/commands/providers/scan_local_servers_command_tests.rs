use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::ScanLocalServersUseCaseResponse;
use cyrano_application::use_cases::providers::MockScanLocalServersUseCase;
use cyrano_domain::entities::ServerProbe;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(scan_local_servers: MockScanLocalServersUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(scan_local_servers);
    app
}

#[tokio::test]
async fn the_ui_gets_which_servers_answer_and_their_models() {
    let mut scan_local_servers = MockScanLocalServersUseCase::default();
    scan_local_servers.expect_execute().times(1).returning(|| {
        Ok(ScanLocalServersUseCaseResponse {
            servers: vec![ServerProbe {
                id: "ollama".into(),
                base_url: "http://localhost:11434/v1".into(),
                reachable: true,
                models: vec!["qwen3".into()],
                error: Some("slow".into()),
            }],
        })
    });
    let app = app_with(scan_local_servers);

    let response = scan_local_servers_command(app.state()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"servers": [{
            "id": "ollama",
            "baseUrl": "http://localhost:11434/v1",
            "reachable": true,
            "models": ["qwen3"],
            "error": "slow",
        }]})
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut scan_local_servers = MockScanLocalServersUseCase::default();
    scan_local_servers
        .expect_execute()
        .times(1)
        .returning(|| Err(DomainError::new(ErrorKind::Unavailable, "the database is locked")));
    let app = app_with(scan_local_servers);

    let error = scan_local_servers_command(app.state()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the database is locked")
    );
}
