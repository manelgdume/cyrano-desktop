use super::*;
use crate::services::MockEndAgentRunService;
use cyrano_domain::entities::{AgentRun, AgentRunId, MessageId, SessionId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::repositories::MockAgentRunRepository;
use cyrano_shared::errors::ErrorKind;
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

/// How many runs were recovered, of these that were left going.
async fn recover(left: Vec<AgentRun>, end_run: MockEndAgentRunService) -> Result<usize, DomainError> {
    let mut runs = MockAgentRunRepository::default();
    runs.expect_list_active().times(1).return_const(Ok(left));
    let use_case = RecoverAgentRunsUseCase::new(RecoverAgentRunsUseCaseDeps {
        runs: Arc::new(runs),
        end_run: Arc::new(end_run),
    });
    Ok(use_case.execute().await?.recovered)
}

#[tokio::test]
async fn the_runs_left_going_are_interrupted() {
    let mut end_run = MockEndAgentRunService::default();
    for number in [1, 2] {
        end_run
            .expect_execute()
            .withf(move |request| request.run_id == run(number).id && request.end == AgentRunEnd::Interrupted)
            .times(1)
            .returning(|_| Ok(()));
    }

    let recovered = recover(vec![run(1), run(2)], end_run).await;

    assert_eq!(recovered, Ok(2));
}

#[tokio::test]
async fn a_storage_failure_is_passed_on() {
    let mut end_run = MockEndAgentRunService::default();
    end_run
        .expect_execute()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full").into()));

    let error = recover(vec![run(1)], end_run).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
