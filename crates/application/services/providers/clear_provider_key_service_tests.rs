use super::*;
use cyrano_domain::exceptions::SecretError;
use cyrano_domain::repositories::{MockCachedModelsRepository, MockSecretRepository};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;

/// Clears the key of xAI.
async fn clear(secrets: MockSecretRepository, cached: MockCachedModelsRepository) -> Result<(), DomainError> {
    let service = ClearProviderKeyService::new(ClearProviderKeyServiceDeps {
        secrets: Arc::new(secrets),
        cached: Arc::new(cached),
    });
    service
        .execute(ClearProviderKeyServiceRequest {
            provider_id: ProviderSpec::XAI,
        })
        .await
}

/// The list has the models that key gave access to.
#[tokio::test]
async fn the_model_list_goes_after_the_key() {
    let mut order = Sequence::new();
    let mut secrets = MockSecretRepository::default();
    secrets
        .expect_delete()
        .with(eq("provider:xai"))
        .times(1)
        .in_sequence(&mut order)
        .returning(|_| Ok(()));
    let mut cached = MockCachedModelsRepository::default();
    cached
        .expect_delete()
        .times(1)
        .in_sequence(&mut order)
        .returning(|| Ok(()));

    let result = clear(secrets, cached).await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn the_model_list_stays_with_a_key_that_can_not_be_removed() {
    let mut secrets = MockSecretRepository::default();
    secrets
        .expect_delete()
        .times(1)
        .returning(|_| Err(SecretError::unavailable("the keychain is locked")));

    let error = clear(secrets, MockCachedModelsRepository::default())
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
