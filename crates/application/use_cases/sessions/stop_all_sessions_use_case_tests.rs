use super::*;
use cyrano_domain::entities::{AgentRun, AgentRunId, MessageId, SessionId};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::ports::MockStopAgentRuns;
use cyrano_domain::repositories::MockAgentRunRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

fn run(number: u128) -> AgentRun {
    AgentRun::new(
        AgentRunId(Uuid::from_u128(number)),
        SessionId(Uuid::from_u128(number)),
        MessageId(Uuid::nil()),
        OffsetDateTime::UNIX_EPOCH,
    )
}

async fn stop_all(
    active: StorageResult<Vec<AgentRun>>,
    stop: MockStopAgentRuns,
) -> Result<usize, DomainError> {
    let mut runs = MockAgentRunRepository::default();
    runs.expect_list_active().times(1).return_const(active);
    let use_case = StopAllSessionsUseCase::new(StopAllSessionsUseCaseDeps {
        runs: Arc::new(runs),
        stop: Arc::new(stop),
    });
    Ok(use_case.execute().await?.stopped)
}

#[tokio::test]
async fn it_stops_every_agent_and_says_how_many() {
    let mut stop = MockStopAgentRuns::default();
    stop.expect_execute()
        .with(eq(vec![run(1).id, run(2).id]))
        .times(1)
        .return_const(2_usize);

    let stopped = stop_all(Ok(vec![run(1), run(2)]), stop).await;

    assert_eq!(stopped, Ok(2));
}

#[tokio::test]
async fn a_storage_failure_is_passed_on() {
    let full = StorageError::unavailable("disk full");

    let error = stop_all(Err(full), MockStopAgentRuns::default())
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
