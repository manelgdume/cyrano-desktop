use super::*;
use crate::services::{MockClearProviderKeyService, MockStoreProviderKeyService};
use cyrano_domain::entities::Settings;
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::ports::MockGenerateId;
use cyrano_domain::repositories::{MockCachedModelsRepository, MockSettingsRepository};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use uuid::Uuid;

const NEW: CustomEndpointId = CustomEndpointId(Uuid::from_u128(1));

#[derive(Default)]
struct Mocks {
    settings: MockSettingsRepository,
    store_key: MockStoreProviderKeyService,
    delete_key: MockClearProviderKeyService,
    cached: MockCachedModelsRepository,
    ids: MockGenerateId,
    order: Sequence,
}

impl Mocks {
    /// The user already has an endpoint, `gateway()`. The next one is `NEW`.
    fn with_settings() -> Self {
        let mut mocks = Self::default();
        mocks
            .settings
            .expect_get()
            .returning(|| Ok(settings(vec![gateway()])));
        mocks.ids.expect_execute().return_const(NEW.0);
        mocks
    }

    /// Then `vllm()` is saved with the other one.
    fn expect_saved(&mut self) {
        self.settings
            .expect_save()
            .with(eq(settings(vec![gateway(), vllm()])))
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|_| Ok(()));
    }

    /// First, its key goes to the keychain.
    fn expect_key_stored(&mut self, key: &'static str) {
        self.store_key
            .expect_execute()
            .withf(move |request| request.provider_id == vllm().provider_id() && request.key == key)
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|_| Ok(()));
    }

    /// The key does not stay in the keychain.
    fn expect_key_deleted(&mut self) {
        self.delete_key
            .expect_execute()
            .withf(|request| request.provider_id == vllm().provider_id())
            .times(1)
            .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "locked")));
    }

    /// And then the models are fetched again.
    fn expect_models_forgotten(&mut self) {
        self.cached
            .expect_delete()
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|| Ok(()));
    }

    async fn create(
        self,
        name: &str,
        base_url: &str,
        api_key: Option<&str>,
    ) -> Result<Settings, DomainError> {
        let use_case = CreateCustomEndpointUseCase::new(CreateCustomEndpointUseCaseDeps {
            settings: Arc::new(self.settings),
            store_key: Arc::new(self.store_key),
            delete_key: Arc::new(self.delete_key),
            cached: Arc::new(self.cached),
            ids: Arc::new(self.ids),
        });
        let request = CreateCustomEndpointUseCaseRequest {
            name: name.into(),
            base_url: base_url.into(),
            api_key: api_key.map(String::from),
        };
        Ok(use_case.execute(request).await?.settings)
    }
}

fn settings(custom_endpoints: Vec<CustomEndpoint>) -> Settings {
    Settings {
        custom_endpoints,
        ..Settings::default()
    }
}

fn gateway() -> CustomEndpoint {
    CustomEndpoint {
        id: CustomEndpointId(Uuid::from_u128(9)),
        name: "Gateway".into(),
        base_url: "https://gateway/v1".into(),
    }
}

fn vllm() -> CustomEndpoint {
    CustomEndpoint {
        id: NEW,
        name: "vLLM".into(),
        base_url: "http://gpu:8000/v1".into(),
    }
}

#[tokio::test]
async fn it_is_added_tidied_up_with_its_key_and_the_models_are_listed_again() {
    let mut mocks = Mocks::with_settings();
    mocks.expect_key_stored("s3cret");
    mocks.expect_saved();
    mocks.expect_models_forgotten();

    let created = mocks
        .create(" vLLM ", " http://gpu:8000/v1// ", Some("s3cret"))
        .await;

    assert_eq!(created, Ok(settings(vec![gateway(), vllm()])));
}

#[tokio::test]
async fn the_key_is_optional() {
    for key in [None, Some(""), Some("  ")] {
        let mut mocks = Mocks::with_settings();
        mocks.expect_saved();
        mocks.expect_models_forgotten();

        let created = mocks.create("vLLM", "http://gpu:8000/v1", key).await;

        assert_eq!(created, Ok(settings(vec![gateway(), vllm()])), "{key:?}");
    }
}

#[tokio::test]
async fn an_endpoint_without_a_name_or_a_web_address_is_refused() {
    for (name, base_url, reason) in [
        ("  ", "http://gpu:8000/v1", "endpoint.name"),
        ("vLLM", "gpu:8000/v1", "must start with http:// or https://"),
        ("vLLM", "", "must start with http:// or https://"),
    ] {
        let mocks = Mocks::with_settings();

        let error = mocks.create(name, base_url, Some("s3cret")).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{name:?} at {base_url:?}");
        assert!(error.message.contains(reason), "{error}");
    }
}

/// Trying again would add it twice.
#[tokio::test]
async fn an_endpoint_whose_key_is_not_stored_is_not_saved() {
    let mut mocks = Mocks::with_settings();
    mocks
        .store_key
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "the keychain is locked")));
    mocks.expect_key_deleted();

    let error = mocks
        .create("vLLM", "http://gpu:8000/v1", Some("s3cret"))
        .await
        .unwrap_err();

    assert!(error.message.contains("the keychain is locked"), "{error}");
}

#[tokio::test]
async fn an_endpoint_that_is_not_saved_leaves_no_key() {
    let mut mocks = Mocks::with_settings();
    mocks.expect_key_stored("s3cret");
    mocks.expect_key_deleted();
    mocks
        .settings
        .expect_save()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));

    let error = mocks
        .create("vLLM", "http://gpu:8000/v1", Some("s3cret"))
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("disk full"), "{error}");
}
