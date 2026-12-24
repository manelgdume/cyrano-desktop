use super::*;
use cyrano_domain::entities::{AgentRun, AgentRunId, MessageId, SessionId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::ports::MockEmitEvent;
use cyrano_domain::repositories::MockAgentRunRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

fn run() -> AgentRun {
    AgentRun::new(
        AgentRunId(Uuid::from_u128(1)),
        SessionId(Uuid::from_u128(2)),
        MessageId(Uuid::from_u128(3)),
        OffsetDateTime::UNIX_EPOCH,
    )
}

async fn save(runs: MockAgentRunRepository, events: MockEmitEvent) -> Result<(), DomainError> {
    let service = SaveAgentRunService::new(SaveAgentRunServiceDeps {
        runs: Arc::new(runs),
        events: Arc::new(events),
    });
    service.execute(SaveAgentRunServiceRequest { run: &run() }).await
}

#[tokio::test]
async fn a_run_is_saved_and_shown() {
    let mut runs = MockAgentRunRepository::default();
    runs.expect_update()
        .with(eq(run()))
        .times(1)
        .returning(|_| Ok(()));
    let mut events = MockEmitEvent::default();
    events
        .expect_execute()
        .with(eq(DomainEvent::AgentRunUpdated(run())))
        .times(1)
        .return_const(());

    let saved = save(runs, events).await;

    assert_eq!(saved, Ok(()));
}

#[tokio::test]
async fn a_run_that_can_not_be_saved_is_not_shown() {
    let mut runs = MockAgentRunRepository::default();
    runs.expect_update()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));

    let error = save(runs, MockEmitEvent::default()).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
