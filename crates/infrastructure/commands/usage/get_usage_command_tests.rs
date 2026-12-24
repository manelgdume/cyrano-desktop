use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::{GetUsageUseCaseResponse, ProviderUsage};
use cyrano_application::use_cases::usage::MockGetUsageUseCase;
use cyrano_domain::entities::{ModelUsage, SessionId, SessionUsage, UsageTotal, UsedSession};
use cyrano_domain::value_objects::{Cost, ModelRef, Usage, UsagePeriod};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{from_value, json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

fn app_with(get_usage: MockGetUsageUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(get_usage);
    app
}

fn request(period: &str) -> GetUsageCommandRequest {
    from_value(json!({ "period": period })).unwrap()
}

/// More tokens than fit in 32 bits, as in months of work.
fn total() -> UsageTotal {
    UsageTotal {
        cost: Cost::from_dollars(1.5).unwrap(),
        usage: Usage::from_prompt(5_000_000_100, 5_000_000_000, 0, 20),
        calls: 6,
        free_calls: 1,
        unpriced_calls: 2,
        unmeasured_calls: 3,
    }
}

fn usage() -> GetUsageUseCaseResponse {
    let session = |session| SessionUsage {
        session,
        total: total(),
    };
    GetUsageUseCaseResponse {
        total: total(),
        providers: vec![ProviderUsage {
            id: "openai".into(),
            label: "OpenAI".into(),
            total: total(),
            models: vec![ModelUsage {
                model: ModelRef::new("openai", "gpt-5.5"),
                total: total(),
            }],
        }],
        sessions: vec![
            session(Some(UsedSession {
                id: SessionId(Uuid::nil()),
                title: "Fix it".into(),
                project: "app".into(),
            })),
            session(None),
        ],
    }
}

#[tokio::test]
async fn the_ui_gets_what_was_spent_in_dollars() {
    let mut get_usage = MockGetUsageUseCase::default();
    get_usage
        .expect_execute()
        .withf(|request| request.period == UsagePeriod::Month)
        .times(1)
        .returning(|_| Ok(usage()));
    let app = app_with(get_usage);

    let response = get_usage_command(app.state(), request("month")).await.unwrap();

    let total = json!({
        "dollars": 1.5, "promptTokens": 5_000_000_100_u64, "cachedTokens": 5_000_000_000_u64,
        "outputTokens": 20, "calls": 6, "freeCalls": 1, "unpricedCalls": 2, "unmeasuredCalls": 3,
    });
    let session = json!({"id": Uuid::nil(), "title": "Fix it", "project": "app"});
    assert_eq!(
        to_value(&response).unwrap(),
        json!({
            "total": total,
            "providers": [{
                "id": "openai", "label": "OpenAI", "total": total,
                "models": [{"modelId": "gpt-5.5", "total": total}],
            }],
            "sessions": [{"session": session, "total": total}, {"session": null, "total": total}],
        })
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut get_usage = MockGetUsageUseCase::default();
    get_usage
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "the database is locked")));
    let app = app_with(get_usage);

    let error = get_usage_command(app.state(), request("all")).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the database is locked")
    );
}
