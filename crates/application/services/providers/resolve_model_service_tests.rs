use super::*;
use crate::response::ListVisibleModelsServiceResponse;
use crate::services::MockListVisibleModelsService;
use cyrano_domain::entities::{ModelInfo, Settings};
use cyrano_domain::repositories::MockSettingsRepository;
use cyrano_domain::value_objects::{ModelOptions, ModelRef};
use cyrano_shared::errors::ErrorKind;

fn model(key: &str) -> ModelInfo {
    ModelInfo {
        model: ModelRef::parse(key).unwrap(),
        label: key.into(),
        context_window: 1000,
        local: false,
        options: ModelOptions::default(),
        inputs: None,
    }
}

/// With this default model.
fn saved_settings(default_model: Option<&'static str>) -> MockSettingsRepository {
    let mut settings = MockSettingsRepository::default();
    settings.expect_get().times(1).returning(move || {
        Ok(Settings {
            default_model: default_model.map(|key| ModelRef::parse(key).unwrap()),
            ..Settings::default()
        })
    });
    settings
}

fn visible_models(keys: &'static [&'static str]) -> MockListVisibleModelsService {
    let mut visible = MockListVisibleModelsService::default();
    visible.expect_execute().times(1).returning(|| {
        Ok(ListVisibleModelsServiceResponse {
            models: keys.iter().map(|key| model(key)).collect(),
        })
    });
    visible
}

async fn resolve(
    settings: MockSettingsRepository,
    visible: MockListVisibleModelsService,
    session_model: Option<&ModelRef>,
) -> Result<ModelRef, DomainError> {
    let service = ResolveModelService::new(ResolveModelServiceDeps {
        settings: Arc::new(settings),
        visible: Arc::new(visible),
    });
    let response = service
        .execute(ResolveModelServiceRequest { session_model })
        .await?;
    Ok(response.model)
}

/// Even one that is gone: the user picked it.
#[tokio::test]
async fn the_model_of_the_session_wins() {
    let picked = ModelRef::new("openai", "gone");

    let model = resolve(
        MockSettingsRepository::default(),
        MockListVisibleModelsService::default(),
        Some(&picked),
    )
    .await;

    assert_eq!(model, Ok(picked));
}

#[tokio::test]
async fn otherwise_it_is_the_default_while_it_can_be_picked_or_the_first() {
    for (default_model, expected) in [
        (Some("openai/second"), "openai/second"),
        (Some("openai/hidden"), "openai/first"),
        (None, "openai/first"),
    ] {
        let visible = visible_models(&["openai/first", "openai/second"]);

        let model = resolve(saved_settings(default_model), visible, None)
            .await
            .unwrap();

        assert_eq!(model.key(), expected, "{default_model:?}");
    }
}

#[tokio::test]
async fn without_any_model_the_user_is_told_what_to_do() {
    let error = resolve(saved_settings(None), visible_models(&[]), None)
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("Add an API key in Settings"), "{error}");
}
