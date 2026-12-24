use super::*;
use crate::services::MockStoreProviderKeyService;
use cyrano_domain::exceptions::SecretError;

#[tokio::test]
async fn the_key_of_the_provider_is_stored_or_the_user_told_why_not() {
    let locked = SecretError::unavailable("the keychain is locked");
    for stored in [Ok(()), Err(DomainError::from(locked))] {
        let mut store = MockStoreProviderKeyService::default();
        store
            .expect_execute()
            .withf(|request| (request.provider_id, request.key) == ("openai", "s3cret"))
            .times(1)
            .return_const(stored.clone());
        let use_case = SaveProviderKeyUseCase::new(SaveProviderKeyUseCaseDeps {
            store: Arc::new(store),
        });

        let result = use_case
            .execute(SaveProviderKeyUseCaseRequest {
                provider_id: "openai".into(),
                key: "s3cret".into(),
            })
            .await;

        assert_eq!(result, stored);
    }
}
