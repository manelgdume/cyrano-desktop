use super::*;
use crate::response::ReadProviderKeyServiceResponse;
use crate::services::MockReadProviderKeyService;
use cyrano_domain::entities::ProviderSpec;
use cyrano_domain::exceptions::SecretError;
use cyrano_shared::errors::ErrorKind;

fn anthropic() -> ProviderSpec {
    ProviderSpec::catalog().remove(0)
}

fn ollama() -> ProviderSpec {
    ProviderSpec::local(ProviderSpec::OLLAMA, "Ollama", "http://localhost:11434/v1")
}

/// The key kept for this provider.
fn kept_key(spec: &ProviderSpec, key: Option<&'static str>) -> MockReadProviderKeyService {
    let provider_id = spec.id.clone();
    let mut keys = MockReadProviderKeyService::default();
    keys.expect_execute()
        .withf(move |request| request.provider_id == provider_id)
        .times(1)
        .returning(move |_| {
            Ok(ReadProviderKeyServiceResponse {
                key: key.map(String::from),
            })
        });
    keys
}

async fn build(keys: MockReadProviderKeyService, spec: &ProviderSpec) -> Result<ProviderConfig, DomainError> {
    let service = BuildProviderConfigService::new(BuildProviderConfigServiceDeps { keys: Arc::new(keys) });
    let response = service
        .execute(BuildProviderConfigServiceRequest { spec })
        .await?;
    Ok(response.config)
}

#[tokio::test]
async fn it_has_the_providers_key_if_there_is_one() {
    for (spec, key) in [
        (anthropic(), Some("s3cret")),
        (ollama(), Some("s3cret")),
        (ollama(), None),
    ] {
        let config = build(kept_key(&spec, key), &spec).await;

        let expected = ProviderConfig {
            id: spec.id.clone(),
            label: spec.label.clone(),
            kind: spec.kind,
            family: spec.family,
            base_url: spec.base_url.clone(),
            api_key: key.map(String::from),
            local: spec.local,
        };
        assert_eq!(config, Ok(expected), "{} with {key:?}", spec.id);
    }
}

#[tokio::test]
async fn a_provider_that_needs_a_key_can_not_be_reached_without_it() {
    let spec = anthropic();

    let error = build(kept_key(&spec, None), &spec).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("No API key for Anthropic"), "{error}");
}

/// It is not the same as having none.
#[tokio::test]
async fn a_key_that_can_not_be_read_is_an_error() {
    let mut keys = MockReadProviderKeyService::default();
    keys.expect_execute()
        .times(1)
        .returning(|_| Err(SecretError::unavailable("the keychain is locked").into()));

    let error = build(keys, &ollama()).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("the keychain is locked"), "{error}");
}
