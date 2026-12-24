use super::*;
use cyrano_domain::entities::{PermissionRule, PermissionRuleId};
use cyrano_domain::repositories::MockPermissionRuleRepository;
use time::OffsetDateTime;
use uuid::Uuid;

fn rule() -> PermissionRule {
    PermissionRule {
        id: PermissionRuleId(Uuid::from_u128(1)),
        tool: "bash".into(),
        pattern: Some("cargo test".into()),
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

#[tokio::test]
async fn it_gives_what_is_always_allowed() {
    let mut rules = MockPermissionRuleRepository::default();
    rules.expect_list().times(1).returning(|| Ok(vec![rule()]));
    let use_case = ListPermissionRulesUseCase::new(ListPermissionRulesUseCaseDeps {
        rules: Arc::new(rules),
    });

    let response = use_case.execute().await;

    assert_eq!(response.unwrap().rules, [rule()]);
}
