use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::SettingsResponse;
use cyrano_application::response::CreateCustomEndpointUseCaseResponse;
use cyrano_application::use_cases::providers::MockCreateCustomEndpointUseCase;
use cyrano_domain::entities::Settings;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(create_custom_endpoint: MockCreateCustomEndpointUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(create_custom_endpoint);
    app
}

fn request(api_key: Option<&str>) -> CreateCustomEndpointCommandRequest {
    CreateCustomEndpointCommandRequest {
        name: "Team".into(),
        base_url: "https://llm.dev/v1".into(),
        api_key: api_key.map(Into::into),
    }
}

fn settings() -> Settings {
    Settings {
        profile_name: Some("Ada".into()),
        ..Settings::default()
    }
}

#[tokio::test]
async fn it_adds_the_endpoint_and_gives_the_settings() {
    let mut create_custom_endpoint = MockCreateCustomEndpointUseCase::default();
    create_custom_endpoint
        .expect_execute()
        .withf(|request| (request.name.as_str(), request.base_url.as_str()) == ("Team", "https://llm.dev/v1"))
        .times(1)
        .returning(|_| Ok(CreateCustomEndpointUseCaseResponse { settings: settings() }));
    let app = app_with(create_custom_endpoint);

    let response = create_custom_endpoint_command(app.state(), request(None))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"settings": SettingsResponse::from(settings())})
    );
}

#[tokio::test]
async fn a_blank_key_is_no_key() {
    for (api_key, expected) in [(Some("sk-1"), Some("sk-1")), (Some(""), None), (None, None)] {
        let mut create_custom_endpoint = MockCreateCustomEndpointUseCase::default();
        create_custom_endpoint
            .expect_execute()
            .withf(move |request| request.api_key.as_deref() == expected)
            .times(1)
            .returning(|_| Ok(CreateCustomEndpointUseCaseResponse { settings: settings() }));
        let app = app_with(create_custom_endpoint);

        let result = create_custom_endpoint_command(app.state(), request(api_key)).await;

        assert!(result.is_ok(), "{api_key:?}");
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut create_custom_endpoint = MockCreateCustomEndpointUseCase::default();
    create_custom_endpoint.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::InvalidInput,
            "the address is not a URL",
        ))
    });
    let app = app_with(create_custom_endpoint);

    let error = create_custom_endpoint_command(app.state(), request(None))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "the address is not a URL")
    );
}
