use super::*;
use cyrano_domain::exceptions::{SecretError, SecretResult};
use cyrano_domain::repositories::MockSecretRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;

/// Reads the key of xAI, with this in the keychain.
async fn read(kept: SecretResult<Option<String>>) -> Result<Option<String>, DomainError> {
    let mut secrets = MockSecretRepository::default();
    secrets
        .expect_get()
        .with(eq("provider:xai"))
        .times(1)
        .return_once(|_| kept);
    let service = ReadProviderKeyService::new(ReadProviderKeyServiceDeps {
        secrets: Arc::new(secrets),
    });
    let response = service
        .execute(ReadProviderKeyServiceRequest {
            provider_id: ProviderSpec::XAI,
        })
        .await?;
    Ok(response.key)
}

#[tokio::test]
async fn it_is_the_one_kept_for_the_provider_if_any() {
    for kept in [Some("s3cret".to_string()), None] {
        let key = read(Ok(kept.clone())).await;

        assert_eq!(key, Ok(kept));
    }
}

#[tokio::test]
async fn a_locked_keychain_is_an_error() {
    let error = read(Err(SecretError::unavailable("the keychain is locked")))
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
