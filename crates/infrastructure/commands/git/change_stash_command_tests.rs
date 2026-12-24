use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::RepoStatusResponse;
use cyrano_application::request::GitTarget;
use cyrano_application::response::ChangeStashUseCaseResponse;
use cyrano_application::use_cases::git::MockChangeStashUseCase;
use cyrano_domain::entities::{ProjectId, RepoStatus, SessionId, Stash};
use cyrano_domain::value_objects::{StashAction, StashScope};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(change_stash: MockChangeStashUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(change_stash);
    app
}

/// With the action as the UI writes it.
fn request(action: Value) -> ChangeStashCommandRequest {
    from_value(json!({
        "projectId": TARGET.project_id,
        "sessionId": TARGET.session_id,
        "action": action,
    }))
    .unwrap()
}

fn status() -> RepoStatus {
    RepoStatus {
        branch: Some("main".into()),
        ahead: 1,
        ..RepoStatus::default()
    }
}

fn changed() -> ChangeStashUseCaseResponse {
    ChangeStashUseCaseResponse {
        status: status(),
        stashes: vec![Stash {
            id: "stash@{0}".into(),
            message: "WIP".into(),
            time: OffsetDateTime::UNIX_EPOCH,
        }],
    }
}

#[tokio::test]
async fn saving_says_what_to_stash_and_with_which_message() {
    for (action, expected) in [
        (
            json!({"type": "save", "message": "WIP", "scope": "tracked"}),
            StashAction::Save {
                message: Some("WIP".into()),
                scope: StashScope::Tracked,
            },
        ),
        (
            json!({"type": "save", "message": null, "scope": "all"}),
            StashAction::Save {
                message: None,
                scope: StashScope::All,
            },
        ),
        (
            json!({"type": "save", "message": null, "scope": "staged"}),
            StashAction::Save {
                message: None,
                scope: StashScope::Staged,
            },
        ),
    ] {
        let mut change_stash = MockChangeStashUseCase::default();
        change_stash
            .expect_execute()
            .withf(move |request| request.target == TARGET && request.action == expected)
            .times(1)
            .returning(|_| Ok(changed()));
        let app = app_with(change_stash);

        let result = change_stash_command(app.state(), request(action.clone())).await;

        assert!(result.is_ok(), "{action}");
    }
}

#[tokio::test]
async fn every_other_action_names_its_stash() {
    for (action, expected) in [
        (
            json!({"type": "apply", "id": "a"}),
            StashAction::Apply { id: "a".into() },
        ),
        (
            json!({"type": "pop", "id": "a"}),
            StashAction::Pop { id: "a".into() },
        ),
        (
            json!({"type": "drop", "id": "a"}),
            StashAction::Drop { id: "a".into() },
        ),
        (json!({"type": "clear"}), StashAction::Clear),
    ] {
        let mut change_stash = MockChangeStashUseCase::default();
        change_stash
            .expect_execute()
            .withf(move |request| request.target == TARGET && request.action == expected)
            .times(1)
            .returning(|_| Ok(changed()));
        let app = app_with(change_stash);

        let result = change_stash_command(app.state(), request(action.clone())).await;

        assert!(result.is_ok(), "{action}");
    }
}

#[tokio::test]
async fn the_ui_gets_the_status_and_the_stashes_left() {
    let mut change_stash = MockChangeStashUseCase::default();
    change_stash
        .expect_execute()
        .times(1)
        .returning(|_| Ok(changed()));
    let app = app_with(change_stash);

    let response = change_stash_command(app.state(), request(json!({"type": "clear"})))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({
            "status": RepoStatusResponse::from(status()),
            "stashes": [{"id": "stash@{0}", "message": "WIP", "time": "1970-01-01T00:00:00Z"}],
        })
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockChangeStashUseCase::default());
    for (request, reason) in [
        (
            ChangeStashCommandRequest {
                project_id: "nope".into(),
                ..request(json!({"type": "clear"}))
            },
            "invalid project id `nope`",
        ),
        (
            ChangeStashCommandRequest {
                session_id: Some("nope".into()),
                ..request(json!({"type": "clear"}))
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = change_stash_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut change_stash = MockChangeStashUseCase::default();
    change_stash.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::InvalidInput,
            "there is nothing to stash",
        ))
    });
    let app = app_with(change_stash);

    let error = change_stash_command(app.state(), request(json!({"type": "clear"})))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "there is nothing to stash")
    );
}
