use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::SessionResponse;
use cyrano_application::response::UpdateSessionUseCaseResponse;
use cyrano_application::use_cases::sessions::MockUpdateSessionUseCase;
use cyrano_domain::entities::{ProjectId, Session, SessionId};
use cyrano_domain::value_objects::{AgentMode, Change, Effort, ModelRef};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));

fn app_with(update_session: MockUpdateSessionUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(update_session);
    app
}

/// With only these changes, as the UI writes them.
fn request(mut changes: Value) -> UpdateSessionCommandRequest {
    changes["sessionId"] = json!(SESSION);
    from_value(changes).unwrap()
}

fn session() -> Session {
    Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH)
}

/// The use case gets each of these as those changes, and nothing else.
async fn check(cases: impl IntoIterator<Item = (Value, SessionChanges)>) {
    for (changes, expected) in cases {
        let mut update_session = MockUpdateSessionUseCase::default();
        update_session
            .expect_execute()
            .withf(move |request| request.session_id == SESSION && request.changes == expected)
            .times(1)
            .returning(|_| Ok(UpdateSessionUseCaseResponse { session: session() }));
        let app = app_with(update_session);

        let result = update_session_command(app.state(), request(changes.clone())).await;

        assert!(result.is_ok(), "{changes}");
    }
}

#[tokio::test]
async fn every_change_is_passed_on_and_what_is_left_out_is_kept() {
    let all = json!({
        "title": "Fix login",
        "model": {"type": "set", "value": "anthropic/claude-opus-5-5"},
        "agentMode": "plan",
        "effort": {"type": "set", "value": "low"},
        "fast": true,
        "compactAt": {"type": "set", "value": 200_000},
        "baseBranch": {"type": "set", "value": "dev"},
    });
    let expected = SessionChanges {
        title: Some("Fix login".into()),
        model: Change::Set(ModelRef::new("anthropic", "claude-opus-5-5")),
        agent_mode: Some(AgentMode::Plan),
        effort: Change::Set(Effort::Low),
        fast: Some(true),
        compact_at: Change::Set(200_000),
        base_branch: Change::Set("dev".into()),
        ..SessionChanges::default()
    };

    check([(all, expected), (json!({}), SessionChanges::default())]).await;
}

#[tokio::test]
async fn a_reset_or_a_value_that_means_nothing_goes_back_to_the_default() {
    for (model, compact_at, base_branch) in [
        (
            json!({"type": "reset"}),
            json!({"type": "reset"}),
            json!({"type": "reset"}),
        ),
        (
            json!({"type": "set", "value": ""}),
            json!({"type": "set", "value": 0}),
            json!({"type": "set", "value": ""}),
        ),
    ] {
        let changes = json!({
            "model": model,
            "effort": {"type": "reset"},
            "compactAt": compact_at,
            "baseBranch": base_branch,
        });
        let expected = SessionChanges {
            model: Change::Reset,
            effort: Change::Reset,
            compact_at: Change::Reset,
            base_branch: Change::Reset,
            ..SessionChanges::default()
        };

        check([(changes, expected)]).await;
    }
}

#[tokio::test]
async fn every_mode_and_effort_is_passed_on_as_itself() {
    let modes = [
        ("ask", AgentMode::Ask),
        ("agent", AgentMode::Agent),
        ("plan", AgentMode::Plan),
    ];
    let efforts = [
        ("off", Effort::Off),
        ("minimal", Effort::Minimal),
        ("low", Effort::Low),
        ("medium", Effort::Medium),
        ("high", Effort::High),
        ("xhigh", Effort::XHigh),
        ("max", Effort::Max),
    ];

    check(modes.map(|(name, mode)| {
        let changes = SessionChanges {
            agent_mode: Some(mode),
            ..SessionChanges::default()
        };
        (json!({ "agentMode": name }), changes)
    }))
    .await;
    check(efforts.map(|(name, effort)| {
        let changes = SessionChanges {
            effort: Change::Set(effort),
            ..SessionChanges::default()
        };
        (json!({"effort": {"type": "set", "value": name}}), changes)
    }))
    .await;
}

#[tokio::test]
async fn the_ui_gets_the_session_as_it_is_now() {
    let mut update_session = MockUpdateSessionUseCase::default();
    update_session
        .expect_execute()
        .times(1)
        .returning(|_| Ok(UpdateSessionUseCaseResponse { session: session() }));
    let app = app_with(update_session);

    let response = update_session_command(app.state(), request(json!({"fast": true})))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"session": SessionResponse::from(session())})
    );
}

#[tokio::test]
async fn a_session_that_is_not_an_id_or_a_model_that_is_not_a_key_is_refused() {
    let app = app_with(MockUpdateSessionUseCase::default());
    for (request, reason) in [
        (
            UpdateSessionCommandRequest {
                session_id: "nope".into(),
                ..request(json!({}))
            },
            "invalid session id `nope`",
        ),
        (
            request(json!({"model": {"type": "set", "value": "nope"}})),
            "invalid value for model: expected `provider/model`, got `nope`",
        ),
    ] {
        let error = update_session_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut update_session = MockUpdateSessionUseCase::default();
    update_session
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "session not found")));
    let app = app_with(update_session);

    let error = update_session_command(app.state(), request(json!({"fast": true})))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "session not found")
    );
}
