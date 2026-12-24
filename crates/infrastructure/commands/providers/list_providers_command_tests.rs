use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::ListProvidersUseCaseResponse;
use cyrano_application::use_cases::providers::{MockListProvidersUseCase, ProviderStatus};
use cyrano_domain::entities::ProviderSpec;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(list_providers: MockListProvidersUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_providers);
    app
}

fn provider() -> ProviderStatus {
    let anthropic = ProviderSpec::catalog().remove(0);
    ProviderStatus {
        spec: ProviderSpec {
            base_url: Some("https://api.dev".into()),
            hint: Some("Claude models".into()),
            key_placeholder: Some("sk-ant".into()),
            speed_hint: Some("Twice the price".into()),
            ..anthropic
        },
        has_key: false,
    }
}

#[tokio::test]
async fn the_ui_gets_each_provider_and_whether_it_has_a_key() {
    let mut list_providers = MockListProvidersUseCase::default();
    list_providers.expect_execute().times(1).returning(|| {
        Ok(ListProvidersUseCaseResponse {
            providers: vec![provider()],
        })
    });
    let app = app_with(list_providers);

    let response = list_providers_command(app.state()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"providers": [{
            "id": "anthropic",
            "label": "Anthropic",
            "kind": "anthropic",
            "baseUrl": "https://api.dev",
            "needsKey": true,
            "local": false,
            "hasKey": false,
            "hint": "Claude models",
            "keyPlaceholder": "sk-ant",
            "speedHint": "Twice the price",
        }]})
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_providers = MockListProvidersUseCase::default();
    list_providers
        .expect_execute()
        .times(1)
        .returning(|| Err(DomainError::new(ErrorKind::Unavailable, "the keychain is locked")));
    let app = app_with(list_providers);

    let error = list_providers_command(app.state()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the keychain is locked")
    );
}
