use super::*;
use crate::response::{GetSessionServiceResponse, StopAgentsServiceResponse};
use crate::services::{MockGetSessionService, MockPurgeSessionService, MockStopAgentsService};
use cyrano_domain::entities::{ProjectId, Session, SessionId};
use cyrano_shared::errors::ErrorKind;
use mockall::Sequence;
use time::OffsetDateTime;
use uuid::Uuid;

const AGENT: SessionId = SessionId(Uuid::from_u128(1));

fn agent() -> Session {
    Session::new(AGENT, ProjectId(Uuid::nil()), OffsetDateTime::UNIX_EPOCH)
}

/// Deletes `AGENT`: once its agent has stopped, it is read and purged.
async fn delete(purged: Result<(), DomainError>) -> Result<(), DomainError> {
    let mut order = Sequence::new();
    let mut stop_agents = MockStopAgentsService::default();
    stop_agents
        .expect_execute()
        .withf(|request| request.session_ids == [AGENT])
        .times(1)
        .in_sequence(&mut order)
        .returning(|_| Ok(StopAgentsServiceResponse { stopped: 1 }));
    let mut get_session = MockGetSessionService::default();
    get_session
        .expect_execute()
        .withf(|request| request.id == AGENT)
        .times(1)
        .in_sequence(&mut order)
        .returning(|_| Ok(GetSessionServiceResponse { session: agent() }));
    let mut purge = MockPurgeSessionService::default();
    purge
        .expect_execute()
        .withf(|request| *request.session == agent())
        .times(1)
        .in_sequence(&mut order)
        .return_const(purged);
    let use_case = DeleteSessionUseCase::new(DeleteSessionUseCaseDeps {
        stop_agents: Arc::new(stop_agents),
        get_session: Arc::new(get_session),
        purge: Arc::new(purge),
    });
    use_case.execute(DeleteSessionUseCaseRequest { id: AGENT }).await
}

#[tokio::test]
async fn its_agent_stops_and_it_goes_with_everything_it_has() {
    let in_use = DomainError::new(ErrorKind::Unavailable, "the worktree is in use");
    for purged in [Ok(()), Err(in_use)] {
        let result = delete(purged.clone()).await;

        assert_eq!(result, purged);
    }
}

#[tokio::test]
async fn one_whose_agent_can_not_be_stopped_is_kept() {
    let mut stop_agents = MockStopAgentsService::default();
    stop_agents
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "disk full")));
    let use_case = DeleteSessionUseCase::new(DeleteSessionUseCaseDeps {
        stop_agents: Arc::new(stop_agents),
        get_session: Arc::new(MockGetSessionService::default()),
        purge: Arc::new(MockPurgeSessionService::default()),
    });

    let error = use_case
        .execute(DeleteSessionUseCaseRequest { id: AGENT })
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
