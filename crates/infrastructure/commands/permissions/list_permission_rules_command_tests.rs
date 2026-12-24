use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::ListPermissionRulesUseCaseResponse;
use cyrano_application::use_cases::permissions::MockListPermissionRulesUseCase;
use cyrano_domain::entities::{PermissionRule, PermissionRuleId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const RULE: PermissionRuleId = PermissionRuleId(Uuid::from_u128(1));

fn app_with(list_permission_rules: MockListPermissionRulesUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_permission_rules);
    app
}

#[tokio::test]
async fn the_ui_gets_what_is_always_allowed() {
    let mut list_permission_rules = MockListPermissionRulesUseCase::default();
    list_permission_rules.expect_execute().times(1).returning(|| {
        Ok(ListPermissionRulesUseCaseResponse {
            rules: vec![PermissionRule {
                id: RULE,
                tool: "bash".into(),
                pattern: Some("cargo *".into()),
                created_at: OffsetDateTime::UNIX_EPOCH,
            }],
        })
    });
    let app = app_with(list_permission_rules);

    let response = list_permission_rules_command(app.state()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"rules": [{
            "id": RULE,
            "tool": "bash",
            "pattern": "cargo *",
            "createdAt": "1970-01-01T00:00:00Z",
        }]})
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_permission_rules = MockListPermissionRulesUseCase::default();
    list_permission_rules
        .expect_execute()
        .times(1)
        .returning(|| Err(DomainError::new(ErrorKind::Unavailable, "the database is locked")));
    let app = app_with(list_permission_rules);

    let error = list_permission_rules_command(app.state()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the database is locked")
    );
}
