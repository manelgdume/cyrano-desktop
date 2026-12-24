use super::*;
use cyrano_domain::entities::PermissionRuleId;
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::repositories::MockPermissionRuleRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use uuid::Uuid;

const RULE: PermissionRuleId = PermissionRuleId(Uuid::from_u128(1));

/// Deletes `RULE`, which the storage takes like this.
async fn run(deleted: StorageResult<()>) -> Result<(), DomainError> {
    let mut rules = MockPermissionRuleRepository::default();
    rules
        .expect_delete()
        .with(eq(RULE))
        .times(1)
        .return_const(deleted);
    let use_case = DeletePermissionRuleUseCase::new(DeletePermissionRuleUseCaseDeps {
        rules: Arc::new(rules),
    });
    use_case
        .execute(DeletePermissionRuleUseCaseRequest { id: RULE })
        .await
}

#[tokio::test]
async fn the_rule_is_deleted() {
    assert_eq!(run(Ok(())).await, Ok(()));
}

/// The agent would go on without asking.
#[tokio::test]
async fn a_rule_that_can_not_be_deleted_is_an_error() {
    let error = run(Err(StorageError::unavailable("disk full")))
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
