use super::*;
use cyrano_domain::entities::{AgentRun, AgentRunId, MessageId, SessionId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::ports::MockStopAgentRuns;
use cyrano_domain::repositories::MockAgentRunRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

/// The run `number`, of the session with the same number.
fn run(number: u128) -> AgentRun {
    AgentRun::new(
        AgentRunId(Uuid::from_u128(number)),
        session(number),
        MessageId(Uuid::nil()),
        OffsetDateTime::UNIX_EPOCH,
    )
}

fn session(number: u128) -> SessionId {
    SessionId(Uuid::from_u128(number))
}

async fn stop(
    runs: MockAgentRunRepository,
    stop: MockStopAgentRuns,
    session_ids: Vec<SessionId>,
) -> Result<usize, DomainError> {
    let service = StopAgentsService::new(StopAgentsServiceDeps {
        runs: Arc::new(runs),
        stop: Arc::new(stop),
    });
    let response = service.execute(StopAgentsServiceRequest { session_ids }).await?;
    Ok(response.stopped)
}

#[tokio::test]
async fn only_the_agents_of_the_sessions_asked_for_are_stopped() {
    let mut runs = MockAgentRunRepository::default();
    runs.expect_list_active()
        .times(1)
        .returning(|| Ok(vec![run(1), run(2), run(3)]));
    let mut port = MockStopAgentRuns::default();
    port.expect_execute()
        .with(eq(vec![run(1).id, run(3).id]))
        .times(1)
        .return_const(2_usize);

    let stopped = stop(runs, port, vec![session(1), session(3), session(4)]).await;

    assert_eq!(stopped, Ok(2));
}

#[tokio::test]
async fn a_storage_failure_is_passed_on() {
    let mut runs = MockAgentRunRepository::default();
    runs.expect_list_active()
        .times(1)
        .returning(|| Err(StorageError::unavailable("disk full")));

    let error = stop(runs, MockStopAgentRuns::default(), vec![session(1)])
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
