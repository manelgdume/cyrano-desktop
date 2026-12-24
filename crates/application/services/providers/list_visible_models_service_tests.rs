use super::*;
use crate::response::ListAllModelsServiceResponse;
use crate::services::MockListAllModelsService;
use cyrano_domain::entities::{ModelInfo, Settings};
use cyrano_domain::exceptions::StorageError;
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

/// The user hid `openai/hidden`.
fn saved_settings() -> MockSettingsRepository {
    let mut settings = MockSettingsRepository::default();
    settings.expect_get().times(1).returning(|| {
        Ok(Settings {
            hidden_models: vec!["openai/hidden".into()],
            ..Settings::default()
        })
    });
    settings
}

async fn list(all: MockListAllModelsService) -> Result<Vec<ModelInfo>, DomainError> {
    let service = ListVisibleModelsService::new(ListVisibleModelsServiceDeps {
        settings: Arc::new(saved_settings()),
        all: Arc::new(all),
    });
    let response = service.execute().await?;
    Ok(response.models)
}

#[tokio::test]
async fn the_models_the_user_hid_are_left_out() {
    let mut all = MockListAllModelsService::default();
    all.expect_execute().times(1).returning(|| {
        Ok(ListAllModelsServiceResponse {
            models: vec![model("openai/hidden"), model("openai/shown")],
        })
    });

    let models = list(all).await;

    assert_eq!(models, Ok(vec![model("openai/shown")]));
}

#[tokio::test]
async fn a_failure_to_list_them_is_passed_on() {
    let mut all = MockListAllModelsService::default();
    all.expect_execute()
        .times(1)
        .returning(|| Err(StorageError::unavailable("disk full").into()));

    let error = list(all).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
