use super::*;
use crate::services::MockClearProviderKeyService;
use cyrano_domain::exceptions::SecretError;

#[tokio::test]
async fn the_key_of_the_provider_is_deleted_or_the_user_told_why_not() {
    let locked = SecretError::unavailable("the keychain is locked");
    for deleted in [Ok(()), Err(DomainError::from(locked))] {
        let mut delete = MockClearProviderKeyService::default();
        delete
            .expect_execute()
            .withf(|request| request.provider_id == "openai")
            .times(1)
            .return_const(deleted.clone());
        let use_case = DeleteProviderKeyUseCase::new(DeleteProviderKeyUseCaseDeps {
            delete: Arc::new(delete),
        });

        let result = use_case
            .execute(DeleteProviderKeyUseCaseRequest {
                provider_id: "openai",
            })
            .await;

        assert_eq!(result, deleted);
    }
}
