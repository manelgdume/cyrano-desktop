use super::*;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

fn rule(number: u32, pattern: Option<&str>) -> PermissionRule {
    PermissionRule {
        id: PermissionRuleId(Uuid::from_u128(number.into())),
        tool: "bash".into(),
        pattern: pattern.map(str::to_string),
        created_at: OffsetDateTime::UNIX_EPOCH + Duration::milliseconds(number.into()),
    }
}

#[tokio::test]
async fn a_rule_stays_until_it_is_deleted() {
    let database = Arc::new(SqliteClient::open_in_memory().await.unwrap());
    let rules = SqlitePermissionRuleRepository::new(SqlitePermissionRuleRepositoryDeps { database });
    let (first, second) = (rule(1, Some("cargo test")), rule(2, None));

    rules.create(&second).await.unwrap();
    rules.create(&first).await.unwrap();
    assert_eq!(rules.list().await, Ok(vec![first.clone(), second.clone()]));

    rules.delete(first.id).await.unwrap();
    assert_eq!(rules.list().await, Ok(vec![second]));
}
