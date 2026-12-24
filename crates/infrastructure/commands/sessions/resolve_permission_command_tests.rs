use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::sessions::MockResolvePermissionUseCase;
use cyrano_domain::entities::PermissionRequestId;
use cyrano_domain::value_objects::PermissionDecision;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const REQUEST: PermissionRequestId = PermissionRequestId(Uuid::from_u128(1));

fn app_with(resolve_permission: MockResolvePermissionUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(resolve_permission);
    app
}

/// With the decision as the UI writes it.
fn request(request_id: &str, decision: &str) -> ResolvePermissionCommandRequest {
    from_value(json!({ "requestId": request_id, "decision": decision })).unwrap()
}

#[tokio::test]
async fn every_decision_is_passed_on_for_that_request() {
    for (decision, expected) in [
        ("allow", PermissionDecision::Allow),
        ("always_allow", PermissionDecision::AlwaysAllow),
        ("deny", PermissionDecision::Deny),
    ] {
        let mut resolve_permission = MockResolvePermissionUseCase::default();
        resolve_permission
            .expect_execute()
            .withf(move |request| (request.id, request.decision) == (REQUEST, expected))
            .times(1)
            .returning(|_| Ok(()));
        let app = app_with(resolve_permission);

        let result = resolve_permission_command(app.state(), request(&REQUEST.to_string(), decision)).await;

        assert!(result.is_ok(), "{decision}");
    }
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockResolvePermissionUseCase::default());

    let error = resolve_permission_command(app.state(), request("nope", "allow"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid permission request id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut resolve_permission = MockResolvePermissionUseCase::default();
    resolve_permission.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::NotFound,
            "permission request not found",
        ))
    });
    let app = app_with(resolve_permission);

    let error = resolve_permission_command(app.state(), request(&REQUEST.to_string(), "deny"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "permission request not found")
    );
}
