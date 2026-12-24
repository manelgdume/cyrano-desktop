use super::*;
use crate::services::MockClearProviderKeyService;
use cyrano_domain::entities::{CustomEndpointId, Settings};
use cyrano_domain::exceptions::{SecretError, StorageError};
use cyrano_domain::repositories::{MockCachedModelsRepository, MockSettingsRepository};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use uuid::Uuid;

#[derive(Default)]
struct Mocks {
    settings: MockSettingsRepository,
    delete_key: MockClearProviderKeyService,
    cached: MockCachedModelsRepository,
}

impl Mocks {
    /// With the endpoints 1 and 2.
    fn with_endpoints() -> Self {
        let mut mocks = Self::default();
        mocks
            .settings
            .expect_get()
            .times(1)
            .returning(|| Ok(settings(&[1, 2])));
        mocks
    }

    async fn delete(self, number: u128) -> Result<Settings, DomainError> {
        let use_case = DeleteCustomEndpointUseCase::new(DeleteCustomEndpointUseCaseDeps {
            settings: Arc::new(self.settings),
            delete_key: Arc::new(self.delete_key),
            cached: Arc::new(self.cached),
        });
        let request = DeleteCustomEndpointUseCaseRequest { id: id(number) };
        Ok(use_case.execute(request).await?.settings)
    }
}

fn id(number: u128) -> CustomEndpointId {
    CustomEndpointId(Uuid::from_u128(number))
}

/// With these endpoints.
fn settings(numbers: &[u128]) -> Settings {
    let endpoint = |number: &u128| CustomEndpoint {
        id: id(*number),
        name: format!("Endpoint {number}"),
        base_url: "http://gpu:8000/v1".into(),
    };
    Settings {
        custom_endpoints: numbers.iter().map(endpoint).collect(),
        ..Settings::default()
    }
}

/// A key that stays in a locked keychain is of no use to anyone.
#[tokio::test]
async fn it_goes_with_its_key_if_it_can_and_the_models_are_listed_again() {
    let locked = SecretError::unavailable("the keychain is locked");
    for key_deleted in [Ok(()), Err(DomainError::from(locked))] {
        let mut mocks = Mocks::with_endpoints();
        mocks
            .settings
            .expect_save()
            .with(eq(settings(&[2])))
            .times(1)
            .returning(|_| Ok(()));
        mocks
            .delete_key
            .expect_execute()
            .withf(|request| request.provider_id == CustomEndpoint::provider_id_of(id(1)))
            .times(1)
            .return_const(key_deleted.clone());
        mocks.cached.expect_delete().times(1).returning(|| Ok(()));

        let left = mocks.delete(1).await;

        assert_eq!(left, Ok(settings(&[2])), "{key_deleted:?}");
    }
}

#[tokio::test]
async fn one_that_does_not_exist_is_not_found() {
    let error = Mocks::with_endpoints().delete(3).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}

#[tokio::test]
async fn an_endpoint_that_can_not_be_deleted_keeps_its_key() {
    let mut mocks = Mocks::with_endpoints();
    mocks
        .settings
        .expect_save()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));

    let error = mocks.delete(1).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
