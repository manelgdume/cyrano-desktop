use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::ListModelsUseCaseResponse;
use cyrano_application::use_cases::providers::MockListModelsUseCase;
use cyrano_domain::entities::ModelInfo;
use cyrano_domain::value_objects::{Effort, ModelInputs, ModelOptions, ModelRef};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(list_models: MockListModelsUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_models);
    app
}

fn request(all: bool, refresh: bool) -> ListModelsCommandRequest {
    ListModelsCommandRequest { all, refresh }
}

fn model() -> ModelInfo {
    ModelInfo {
        model: ModelRef::new("anthropic", "claude-opus-5-5"),
        label: "Claude Opus 5.5".into(),
        context_window: 200_000,
        local: false,
        options: ModelOptions {
            efforts: vec![
                Effort::Off,
                Effort::Minimal,
                Effort::Low,
                Effort::Medium,
                Effort::High,
                Effort::XHigh,
                Effort::Max,
            ],
            fast: true,
            compaction: vec![100_000],
        },
        inputs: Some(ModelInputs {
            images: true,
            pdfs: false,
            videos: true,
        }),
    }
}

#[tokio::test]
async fn it_says_whether_to_list_all_and_to_ask_the_providers_again() {
    for (all, refresh) in [(true, false), (false, true)] {
        let mut list_models = MockListModelsUseCase::default();
        list_models
            .expect_execute()
            .withf(move |request| (request.all, request.refresh) == (all, refresh))
            .times(1)
            .returning(|_| Ok(ListModelsUseCaseResponse { models: Vec::new() }));
        let app = app_with(list_models);

        let result = list_models_command(app.state(), request(all, refresh)).await;

        assert!(result.is_ok(), "all: {all}, refresh: {refresh}");
    }
}

#[tokio::test]
async fn the_ui_gets_what_each_model_can_do() {
    let mut list_models = MockListModelsUseCase::default();
    list_models.expect_execute().times(1).returning(|_| {
        Ok(ListModelsUseCaseResponse {
            models: vec![model()],
        })
    });
    let app = app_with(list_models);

    let response = list_models_command(app.state(), request(false, false))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"models": [{
            "key": "anthropic/claude-opus-5-5",
            "provider": "anthropic",
            "modelId": "claude-opus-5-5",
            "label": "Claude Opus 5.5",
            "contextWindow": 200_000,
            "local": false,
            "efforts": ["off", "minimal", "low", "medium", "high", "xhigh", "max"],
            "fast": true,
            "compaction": [100_000],
            "inputs": {"images": true, "pdfs": false, "videos": true},
        }]})
    );
}

#[tokio::test]
async fn a_model_nothing_is_known_about_takes_only_text() {
    let mut list_models = MockListModelsUseCase::default();
    list_models.expect_execute().times(1).returning(|_| {
        let unknown = ModelInfo {
            inputs: None,
            ..model()
        };
        Ok(ListModelsUseCaseResponse {
            models: vec![unknown],
        })
    });
    let app = app_with(list_models);

    let response = list_models_command(app.state(), request(false, false))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap()["models"][0]["inputs"],
        json!({"images": false, "pdfs": false, "videos": false})
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_models = MockListModelsUseCase::default();
    list_models.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Unavailable,
            "the provider does not answer",
        ))
    });
    let app = app_with(list_models);

    let error = list_models_command(app.state(), request(false, false))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the provider does not answer")
    );
}
