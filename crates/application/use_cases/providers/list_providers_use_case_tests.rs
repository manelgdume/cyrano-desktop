use super::*;
use crate::response::{ListProviderSpecsServiceResponse, ReadProviderKeyServiceResponse};
use crate::services::{MockListProviderSpecsService, MockReadProviderKeyService};
use cyrano_domain::entities::Settings;
use cyrano_domain::exceptions::SecretError;
use cyrano_domain::repositories::MockSettingsRepository;
use cyrano_shared::errors::ErrorKind;

fn settings() -> Settings {
    Settings {
        profile_name: Some("Ada".into()),
        ..Settings::default()
    }
}

fn provider(id: &str) -> ProviderSpec {
    ProviderSpec::local(id, id, "http://localhost:1234/v1")
}

/// There are two providers: `first` and `second`.
async fn list(keys: MockReadProviderKeyService) -> Result<Vec<ProviderStatus>, DomainError> {
    let mut saved = MockSettingsRepository::default();
    saved.expect_get().times(1).returning(|| Ok(settings()));
    let mut specs = MockListProviderSpecsService::default();
    specs
        .expect_execute()
        .withf(|request| *request.settings == settings())
        .times(1)
        .returning(|_| ListProviderSpecsServiceResponse {
            specs: vec![provider("first"), provider("second")],
        });
    let use_case = ListProvidersUseCase::new(ListProvidersUseCaseDeps {
        settings: Arc::new(saved),
        specs: Arc::new(specs),
        keys: Arc::new(keys),
    });
    Ok(use_case.execute().await?.providers)
}

#[tokio::test]
async fn every_provider_says_whether_it_has_a_key() {
    let mut keys = MockReadProviderKeyService::default();
    for (id, key) in [("first", None), ("second", Some("s3cret"))] {
        keys.expect_execute()
            .withf(move |request| request.provider_id == id)
            .times(1)
            .returning(move |_| {
                let key = key.map(String::from);
                Ok(ReadProviderKeyServiceResponse { key })
            });
    }

    let providers = list(keys).await;

    let expected = [("first", false), ("second", true)].map(|(id, has_key)| ProviderStatus {
        spec: provider(id),
        has_key,
    });
    assert_eq!(providers, Ok(expected.to_vec()));
}

#[tokio::test]
async fn a_locked_keychain_is_an_error_and_not_a_missing_key() {
    let mut keys = MockReadProviderKeyService::default();
    keys.expect_execute()
        .times(1)
        .returning(|_| Err(SecretError::unavailable("the keychain is locked").into()));

    let error = list(keys).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
