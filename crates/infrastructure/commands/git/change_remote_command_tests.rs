use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::ChangeRemoteUseCaseResponse;
use cyrano_application::use_cases::git::MockChangeRemoteUseCase;
use cyrano_domain::entities::{ProjectId, Remote, SessionId};
use cyrano_domain::value_objects::RemoteAction;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(change_remote: MockChangeRemoteUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(change_remote);
    app
}

/// With the action as the UI writes it.
fn request(action: Value) -> ChangeRemoteCommandRequest {
    from_value(json!({
        "projectId": TARGET.project_id,
        "sessionId": TARGET.session_id,
        "action": action,
    }))
    .unwrap()
}

fn changed() -> ChangeRemoteUseCaseResponse {
    ChangeRemoteUseCaseResponse {
        remotes: vec![Remote {
            name: "origin".into(),
            url: "https://git.dev/app".into(),
        }],
        fetch_error: Some("no network".into()),
    }
}

#[tokio::test]
async fn every_action_is_passed_on_to_the_use_case() {
    for (action, expected) in [
        (
            json!({"type": "add", "name": "origin", "url": "https://git.dev/app"}),
            RemoteAction::Add {
                name: "origin".into(),
                url: "https://git.dev/app".into(),
            },
        ),
        (
            json!({"type": "remove", "name": "origin"}),
            RemoteAction::Remove {
                name: "origin".into(),
            },
        ),
    ] {
        let mut change_remote = MockChangeRemoteUseCase::default();
        change_remote
            .expect_execute()
            .withf(move |request| request.target == TARGET && request.action == expected)
            .times(1)
            .returning(|_| Ok(changed()));
        let app = app_with(change_remote);

        let result = change_remote_command(app.state(), request(action.clone())).await;

        assert!(result.is_ok(), "{action}");
    }
}

#[tokio::test]
async fn the_ui_gets_the_remotes_and_why_the_new_one_was_not_fetched() {
    let mut change_remote = MockChangeRemoteUseCase::default();
    change_remote
        .expect_execute()
        .times(1)
        .returning(|_| Ok(changed()));
    let app = app_with(change_remote);

    let response = change_remote_command(app.state(), request(json!({"type": "remove", "name": "origin"})))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({
            "remotes": [{"name": "origin", "url": "https://git.dev/app"}],
            "fetchError": "no network",
        })
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockChangeRemoteUseCase::default());
    for (request, reason) in [
        (
            ChangeRemoteCommandRequest {
                project_id: "nope".into(),
                ..request(json!({"type": "remove", "name": "origin"}))
            },
            "invalid project id `nope`",
        ),
        (
            ChangeRemoteCommandRequest {
                session_id: Some("nope".into()),
                ..request(json!({"type": "remove", "name": "origin"}))
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = change_remote_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut change_remote = MockChangeRemoteUseCase::default();
    change_remote.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Conflict,
            "there is already a remote `origin`",
        ))
    });
    let app = app_with(change_remote);

    let error = change_remote_command(app.state(), request(json!({"type": "remove", "name": "origin"})))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "there is already a remote `origin`")
    );
}
