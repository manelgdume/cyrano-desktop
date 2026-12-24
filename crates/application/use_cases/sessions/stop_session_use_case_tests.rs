use super::*;
use crate::response::StopAgentsServiceResponse;
use crate::services::MockStopAgentsService;
use cyrano_domain::entities::SessionId;
use cyrano_shared::errors::ErrorKind;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));

/// Stops `SESSION`, which had this many agents at work.
async fn stop(working: Result<usize, DomainError>) -> Result<bool, DomainError> {
    let mut stop_agents = MockStopAgentsService::default();
    stop_agents
        .expect_execute()
        .withf(|request| request.session_ids == [SESSION])
        .times(1)
        .return_once(|_| working.map(|stopped| StopAgentsServiceResponse { stopped }));
    let use_case = StopSessionUseCase::new(StopSessionUseCaseDeps {
        stop_agents: Arc::new(stop_agents),
    });
    let request = StopSessionUseCaseRequest { session_id: SESSION };
    Ok(use_case.execute(request).await?.stopped)
}

#[tokio::test]
async fn it_stops_the_agent_and_says_whether_it_was_working() {
    for (working, expected) in [(1, true), (0, false)] {
        let stopped = stop(Ok(working)).await;

        assert_eq!(stopped, Ok(expected));
    }
}

#[tokio::test]
async fn a_failure_is_passed_on() {
    let error = stop(Err(DomainError::new(ErrorKind::Unavailable, "disk full")))
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
