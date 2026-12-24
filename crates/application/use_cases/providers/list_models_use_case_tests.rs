use super::*;
use crate::response::{ListAllModelsServiceResponse, ListVisibleModelsServiceResponse};
use crate::services::{MockListAllModelsService, MockListVisibleModelsService};
use cyrano_domain::entities::ModelInfo;
use cyrano_domain::exceptions::ProviderError;
use cyrano_domain::repositories::MockCachedModelsRepository;
use cyrano_domain::value_objects::{ModelOptions, ModelRef};
use cyrano_shared::errors::ErrorKind;
use mockall::Sequence;

#[derive(Default)]
struct Mocks {
    all: MockListAllModelsService,
    visible: MockListVisibleModelsService,
    cached: MockCachedModelsRepository,
}

impl Mocks {
    async fn list(self, all: bool, refresh: bool) -> Result<Vec<ModelInfo>, DomainError> {
        let use_case = ListModelsUseCase::new(ListModelsUseCaseDeps {
            all: Arc::new(self.all),
            visible: Arc::new(self.visible),
            cached: Arc::new(self.cached),
        });
        let request = ListModelsUseCaseRequest { all, refresh };
        Ok(use_case.execute(request).await?.models)
    }
}

fn model(model_id: &str) -> ModelInfo {
    ModelInfo {
        model: ModelRef::new("openai", model_id),
        label: model_id.into(),
        context_window: 100_000,
        local: false,
        options: ModelOptions::default(),
        inputs: None,
    }
}

#[tokio::test]
async fn the_picker_shows_the_models_the_user_did_not_hide() {
    let mut mocks = Mocks::default();
    mocks.visible.expect_execute().times(1).returning(|| {
        let models = vec![model("shown")];
        Ok(ListVisibleModelsServiceResponse { models })
    });

    let models = mocks.list(false, false).await;

    assert_eq!(models, Ok(vec![model("shown")]));
}

#[tokio::test]
async fn the_settings_show_every_model() {
    let mut mocks = Mocks::default();
    mocks.all.expect_execute().times(1).returning(|| {
        let models = vec![model("shown"), model("hidden")];
        Ok(ListAllModelsServiceResponse { models })
    });

    let models = mocks.list(true, false).await;

    assert_eq!(models, Ok(vec![model("shown"), model("hidden")]));
}

#[tokio::test]
async fn to_refresh_the_kept_list_goes_first() {
    let mut order = Sequence::new();
    let mut mocks = Mocks::default();
    mocks
        .cached
        .expect_delete()
        .times(1)
        .in_sequence(&mut order)
        .returning(|| Ok(()));
    mocks
        .visible
        .expect_execute()
        .times(1)
        .in_sequence(&mut order)
        .returning(|| {
            let models = vec![model("new")];
            Ok(ListVisibleModelsServiceResponse { models })
        });

    let models = mocks.list(false, true).await;

    assert_eq!(models, Ok(vec![model("new")]));
}

#[tokio::test]
async fn models_that_can_not_be_listed_are_an_error() {
    let mut mocks = Mocks::default();
    mocks
        .visible
        .expect_execute()
        .times(1)
        .returning(|| Err(ProviderError::request_failed("offline").into()));

    let error = mocks.list(false, false).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
