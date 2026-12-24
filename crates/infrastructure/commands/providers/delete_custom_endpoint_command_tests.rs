use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::SettingsResponse;
use cyrano_application::response::DeleteCustomEndpointUseCaseResponse;
use cyrano_application::use_cases::providers::MockDeleteCustomEndpointUseCase;
use cyrano_domain::entities::{CustomEndpointId, Settings};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const ENDPOINT: CustomEndpointId = CustomEndpointId(Uuid::from_u128(1));

fn app_with(delete_custom_endpoint: MockDeleteCustomEndpointUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(delete_custom_endpoint);
    app
}

fn request(endpoint_id: &str) -> DeleteCustomEndpointCommandRequest {
    DeleteCustomEndpointCommandRequest {
        endpoint_id: endpoint_id.into(),
    }
}

fn settings() -> Settings {
    Settings {
        profile_name: Some("Ada".into()),
        ..Settings::default()
    }
}

#[tokio::test]
async fn it_deletes_the_endpoint_and_gives_the_settings() {
    let mut delete_custom_endpoint = MockDeleteCustomEndpointUseCase::default();
    delete_custom_endpoint
        .expect_execute()
        .withf(|request| request.id == ENDPOINT)
        .times(1)
        .returning(|_| Ok(DeleteCustomEndpointUseCaseResponse { settings: settings() }));
    let app = app_with(delete_custom_endpoint);

    let response = delete_custom_endpoint_command(app.state(), request(&ENDPOINT.to_string()))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"settings": SettingsResponse::from(settings())})
    );
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockDeleteCustomEndpointUseCase::default());

    let error = delete_custom_endpoint_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid endpoint id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut delete_custom_endpoint = MockDeleteCustomEndpointUseCase::default();
    delete_custom_endpoint
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "endpoint not found")));
    let app = app_with(delete_custom_endpoint);

    let error = delete_custom_endpoint_command(app.state(), request(&ENDPOINT.to_string()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "endpoint not found")
    );
}
