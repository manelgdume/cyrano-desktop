use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::permissions::MockDeletePermissionRuleUseCase;
use cyrano_domain::entities::PermissionRuleId;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const RULE: PermissionRuleId = PermissionRuleId(Uuid::from_u128(1));

fn app_with(delete_permission_rule: MockDeletePermissionRuleUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(delete_permission_rule);
    app
}

fn request(rule_id: &str) -> DeletePermissionRuleCommandRequest {
    DeletePermissionRuleCommandRequest {
        rule_id: rule_id.into(),
    }
}

#[tokio::test]
async fn it_deletes_the_rule_with_that_id() {
    let mut delete_permission_rule = MockDeletePermissionRuleUseCase::default();
    delete_permission_rule
        .expect_execute()
        .withf(|request| request.id == RULE)
        .times(1)
        .returning(|_| Ok(()));
    let app = app_with(delete_permission_rule);

    let result = delete_permission_rule_command(app.state(), request(&RULE.to_string())).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockDeletePermissionRuleUseCase::default());

    let error = delete_permission_rule_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid permission rule id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut delete_permission_rule = MockDeletePermissionRuleUseCase::default();
    delete_permission_rule
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "permission rule not found")));
    let app = app_with(delete_permission_rule);

    let error = delete_permission_rule_command(app.state(), request(&RULE.to_string()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "permission rule not found")
    );
}
