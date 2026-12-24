use super::*;
use cyrano_domain::entities::{SessionId, UsageEntryId, UsageTotal, UsedSession};
use cyrano_domain::value_objects::{ModelRef, Usage, UsageCharge};
use time::Duration;
use uuid::Uuid;

/// Two sessions of the project "app".
async fn ledger() -> (SqliteUsageRepository, Arc<SqliteClient>) {
    let database = Arc::new(SqliteClient::open_in_memory().await.unwrap());
    let id = |number: u128| Uuid::from_u128(number).to_string();
    let project = "INSERT INTO projects (id, name, root_path, created_at) VALUES (?, 'app', '/app', 0)";
    database.execute(sqlx::query(project).bind(id(9))).await.unwrap();
    for number in [1, 2] {
        let session = "INSERT INTO sessions (id, project_id, title, created_at, updated_at)
            VALUES (?, ?, 'task ' || ?, 0, 0)";
        let statement = sqlx::query(session)
            .bind(id(number))
            .bind(id(9))
            .bind(number as i64);
        database.execute(statement).await.unwrap();
    }
    let ledger = SqliteUsageRepository::new(SqliteUsageRepositoryDeps {
        database: database.clone(),
    });
    (ledger, database)
}

fn day(day: i64) -> OffsetDateTime {
    OffsetDateTime::UNIX_EPOCH + Duration::days(day)
}

fn usage() -> Usage {
    Usage {
        input_tokens: 1,
        output_tokens: 2,
        cache_read_tokens: 3,
        cache_write_tokens: 4,
    }
}

/// A call of `session` on that day, with `usage()`.
fn entry(on: i64, session: u128, model: &str, charge: UsageCharge) -> UsageEntry {
    UsageEntry {
        id: UsageEntryId(Uuid::now_v7()),
        created_at: day(on),
        session_id: SessionId(Uuid::from_u128(session)),
        model: ModelRef::parse(model).unwrap(),
        usage: usage(),
        charge,
    }
}

fn priced(picodollars: u64) -> UsageCharge {
    UsageCharge::Priced(Cost::from_picodollars(picodollars))
}

/// A call, and what it adds.
fn call(cost: u64) -> UsageTotal {
    UsageTotal {
        cost: Cost::from_picodollars(cost),
        usage: usage(),
        calls: 1,
        ..UsageTotal::default()
    }
}

async fn fill(ledger: &SqliteUsageRepository, entries: &[UsageEntry]) {
    for entry in entries {
        ledger.create(entry).await.unwrap();
    }
}

#[tokio::test]
async fn what_each_model_used_goes_from_the_most_expensive() {
    let (ledger, _) = ledger().await;
    fill(
        &ledger,
        &[
            entry(1, 1, "ollama/gemma4", UsageCharge::Free),
            entry(1, 1, "openai/gpt-5.5", priced(10)),
            entry(2, 1, "openai/gpt-5.5", UsageCharge::Unmeasured),
            entry(2, 2, "xai/grok-4.6", priced(30)),
            entry(2, 2, "custom-1/llama", UsageCharge::Unpriced),
            entry(2, 2, "custom-1/llama", UsageCharge::Unpriced),
        ],
    )
    .await;

    let models = ledger.sum_by_model(None).await.unwrap();

    let expected = |model: &str, total| ModelUsage {
        model: ModelRef::parse(model).unwrap(),
        total,
    };
    let cut = UsageTotal {
        unmeasured_calls: 1,
        ..call(0)
    };
    let unpriced = UsageTotal {
        unpriced_calls: 1,
        ..call(0)
    };
    let free = UsageTotal {
        free_calls: 1,
        ..call(0)
    };
    assert_eq!(
        models,
        [
            expected("xai/grok-4.6", call(30)),
            expected("openai/gpt-5.5", call(10) + cut),
            expected("custom-1/llama", unpriced + unpriced),
            expected("ollama/gemma4", free),
        ]
    );
}

#[tokio::test]
async fn what_deleted_sessions_spent_stays_in_a_single_line() {
    let (ledger, database) = ledger().await;
    fill(
        &ledger,
        &[
            entry(1, 1, "xai/grok-4.6", priced(5)),
            entry(1, 2, "xai/grok-4.6", priced(20)),
            entry(1, 3, "xai/grok-4.6", priced(1)),
        ],
    )
    .await;
    let deleted = sqlx::query("DELETE FROM sessions WHERE title = 'task 2'");
    database.execute(deleted).await.unwrap();

    let sessions = ledger.sum_by_session(None).await.unwrap();

    let first = UsedSession {
        id: SessionId(Uuid::from_u128(1)),
        title: "task 1".into(),
        project: "app".into(),
    };
    assert_eq!(
        sessions,
        [
            SessionUsage {
                session: None,
                total: call(20) + call(1),
            },
            SessionUsage {
                session: Some(first),
                total: call(5),
            },
        ]
    );
}

#[tokio::test]
async fn a_period_leaves_out_what_came_before() {
    let (ledger, _) = ledger().await;
    fill(
        &ledger,
        &[
            entry(1, 1, "xai/grok-4.6", priced(5)),
            entry(2, 1, "xai/grok-4.6", priced(20)),
        ],
    )
    .await;

    for (since, expected) in [
        (None, vec![call(5) + call(20)]),
        (Some(day(2)), vec![call(20)]),
        (Some(day(3)), vec![]),
    ] {
        let models = ledger.sum_by_model(since).await.unwrap();
        let sessions = ledger.sum_by_session(since).await.unwrap();

        let of_models: Vec<UsageTotal> = models.iter().map(|usage| usage.total).collect();
        let of_sessions: Vec<UsageTotal> = sessions.iter().map(|usage| usage.total).collect();
        assert_eq!((&of_models, &of_sessions), (&expected, &expected), "{since:?}");
    }
}
