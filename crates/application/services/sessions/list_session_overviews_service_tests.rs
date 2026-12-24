use super::*;
use cyrano_domain::entities::{AgentRunId, MessageId, ProjectId, Session};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::repositories::{MockAgentRunRepository, MockSessionRepository};
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

fn session(number: u128) -> Session {
    let id = SessionId(Uuid::from_u128(number));
    Session::new(id, ProjectId(Uuid::nil()), OffsetDateTime::UNIX_EPOCH)
}

/// A run of the session `number`.
fn run(number: u128) -> AgentRun {
    AgentRun::new(
        AgentRunId(Uuid::from_u128(number)),
        session(number).id,
        MessageId(Uuid::nil()),
        OffsetDateTime::UNIX_EPOCH,
    )
}

async fn list(
    sessions: MockSessionRepository,
    runs: MockAgentRunRepository,
) -> Result<Vec<SessionOverview>, DomainError> {
    let service = ListSessionOverviewsService::new(ListSessionOverviewsServiceDeps {
        sessions: Arc::new(sessions),
        runs: Arc::new(runs),
    });
    Ok(service.execute().await?.sessions)
}

#[tokio::test]
async fn each_session_comes_with_its_last_run_if_it_has_one() {
    let mut sessions = MockSessionRepository::default();
    sessions
        .expect_list_active()
        .times(1)
        .returning(|| Ok(vec![session(1), session(2), session(3)]));
    let mut runs = MockAgentRunRepository::default();
    runs.expect_list_last()
        .times(1)
        .returning(|| Ok(vec![run(3), run(1)]));

    let overviews = list(sessions, runs).await;

    let expected = [(1, Some(run(1))), (2, None), (3, Some(run(3)))]
        .map(|(number, last_run)| SessionOverview {
            session: session(number),
            last_run,
        })
        .to_vec();
    assert_eq!(overviews, Ok(expected));
}

#[tokio::test]
async fn a_storage_failure_is_passed_on() {
    let mut sessions = MockSessionRepository::default();
    sessions.expect_list_active().times(1).returning(|| Ok(vec![]));
    let mut runs = MockAgentRunRepository::default();
    runs.expect_list_last()
        .times(1)
        .returning(|| Err(StorageError::unavailable("disk full")));

    let error = list(sessions, runs).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
