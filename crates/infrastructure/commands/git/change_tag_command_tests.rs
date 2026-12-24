use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::ChangeTagUseCaseResponse;
use cyrano_application::use_cases::git::MockChangeTagUseCase;
use cyrano_domain::entities::{ProjectId, SessionId, Tag};
use cyrano_domain::value_objects::TagAction;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(change_tag: MockChangeTagUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(change_tag);
    app
}

/// With the action as the UI writes it.
fn request(action: Value) -> ChangeTagCommandRequest {
    from_value(json!({
        "projectId": TARGET.project_id,
        "sessionId": TARGET.session_id,
        "action": action,
    }))
    .unwrap()
}

fn changed() -> ChangeTagUseCaseResponse {
    ChangeTagUseCaseResponse {
        tags: vec![Tag {
            name: "v1".into(),
            summary: "First release".into(),
        }],
    }
}

#[tokio::test]
async fn every_action_is_passed_on_to_the_use_case() {
    for (action, expected) in [
        (
            json!({"type": "create", "name": "v1", "message": "First release"}),
            TagAction::Create {
                name: "v1".into(),
                message: Some("First release".into()),
            },
        ),
        (
            json!({"type": "create", "name": "v1", "message": null}),
            TagAction::Create {
                name: "v1".into(),
                message: None,
            },
        ),
        (
            json!({"type": "delete", "name": "v1"}),
            TagAction::Delete { name: "v1".into() },
        ),
        (
            json!({"type": "delete_remote", "remote": "origin", "name": "v1"}),
            TagAction::DeleteRemote {
                remote: "origin".into(),
                name: "v1".into(),
            },
        ),
        (json!({"type": "push"}), TagAction::Push),
    ] {
        let mut change_tag = MockChangeTagUseCase::default();
        change_tag
            .expect_execute()
            .withf(move |request| request.target == TARGET && request.action == expected)
            .times(1)
            .returning(|_| Ok(changed()));
        let app = app_with(change_tag);

        let result = change_tag_command(app.state(), request(action.clone())).await;

        assert!(result.is_ok(), "{action}");
    }
}

#[tokio::test]
async fn the_ui_gets_the_tags_after_the_change() {
    let mut change_tag = MockChangeTagUseCase::default();
    change_tag.expect_execute().times(1).returning(|_| Ok(changed()));
    let app = app_with(change_tag);

    let response = change_tag_command(app.state(), request(json!({"type": "push"})))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"tags": [{"name": "v1", "summary": "First release"}]})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockChangeTagUseCase::default());
    for (request, reason) in [
        (
            ChangeTagCommandRequest {
                project_id: "nope".into(),
                ..request(json!({"type": "push"}))
            },
            "invalid project id `nope`",
        ),
        (
            ChangeTagCommandRequest {
                session_id: Some("nope".into()),
                ..request(json!({"type": "push"}))
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = change_tag_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut change_tag = MockChangeTagUseCase::default();
    change_tag.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Conflict,
            "there is already a tag `v1`",
        ))
    });
    let app = app_with(change_tag);

    let error = change_tag_command(app.state(), request(json!({"type": "push"})))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "there is already a tag `v1`")
    );
}
