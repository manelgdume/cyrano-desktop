use super::*;
use cyrano_domain::exceptions::SecretError;
use cyrano_domain::repositories::{MockCachedModelsRepository, MockSecretRepository};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;

/// Stores a key for xAI.
async fn store(
    secrets: MockSecretRepository,
    cached: MockCachedModelsRepository,
    key: &str,
) -> Result<(), DomainError> {
    let service = StoreProviderKeyService::new(StoreProviderKeyServiceDeps {
        secrets: Arc::new(secrets),
        cached: Arc::new(cached),
    });
    service
        .execute(StoreProviderKeyServiceRequest {
            provider_id: ProviderSpec::XAI,
            key,
        })
        .await
}

#[tokio::test]
async fn the_key_is_kept_trimmed_and_then_the_models_are_listed_again() {
    let mut order = Sequence::new();
    let mut secrets = MockSecretRepository::default();
    secrets
        .expect_save()
        .with(eq("provider:xai"), eq("xai-1"))
        .times(1)
        .in_sequence(&mut order)
        .returning(|_, _| Ok(()));
    let mut cached = MockCachedModelsRepository::default();
    cached
        .expect_delete()
        .times(1)
        .in_sequence(&mut order)
        .returning(|| Ok(()));

    let result = store(secrets, cached, " xai-1\n").await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn a_blank_key_is_refused() {
    let error = store(
        MockSecretRepository::default(),
        MockCachedModelsRepository::default(),
        " \n",
    )
    .await
    .unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("api_key"), "{error}");
}

#[tokio::test]
async fn the_model_list_stays_when_the_key_can_not_be_kept() {
    let mut secrets = MockSecretRepository::default();
    secrets
        .expect_save()
        .times(1)
        .returning(|_, _| Err(SecretError::unavailable("the keychain is locked")));

    let error = store(secrets, MockCachedModelsRepository::default(), "xai-1")
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
