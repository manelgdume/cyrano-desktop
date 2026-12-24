use super::*;
use crate::response::ListSessionOverviewsServiceResponse;
use crate::services::MockListSessionOverviewsService;
use cyrano_domain::entities::{
    AgentRun, AgentRunId, MessageId, ProjectId, Session, SessionId, SessionOverview,
};
use cyrano_domain::value_objects::{AgentRunEnd, AgentRunState};
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

/// A session whose agent is like this.
fn session(number: u128, state: AgentRunState) -> SessionOverview {
    let now = OffsetDateTime::UNIX_EPOCH;
    let id = SessionId(Uuid::from_u128(number));
    let run = AgentRun::new(AgentRunId(Uuid::nil()), id, MessageId(Uuid::nil()), now);
    SessionOverview {
        session: Session::new(id, ProjectId(Uuid::nil()), now),
        last_run: Some(AgentRun { state, ..run }),
    }
}

async fn list(
    listed: Result<Vec<SessionOverview>, DomainError>,
) -> Result<Vec<SessionOverview>, DomainError> {
    let mut list_overviews = MockListSessionOverviewsService::default();
    list_overviews
        .expect_execute()
        .times(1)
        .return_once(|| listed.map(|sessions| ListSessionOverviewsServiceResponse { sessions }));
    let use_case = ListInboxUseCase::new(ListInboxUseCaseDeps {
        list_overviews: Arc::new(list_overviews),
    });
    Ok(use_case.execute().await?.sessions)
}

#[tokio::test]
async fn it_has_the_sessions_that_need_the_user_most_urgent_first() {
    let working = session(1, AgentRunState::Running);
    let asks = session(2, AgentRunState::Ended(AgentRunEnd::Replied));
    let blocked = session(3, AgentRunState::NeedsPermission);

    let inbox = list(Ok(vec![working, asks.clone(), blocked.clone()])).await;

    assert_eq!(inbox, Ok(vec![blocked, asks]));
}

#[tokio::test]
async fn sessions_that_can_not_be_read_are_an_error_and_not_an_empty_inbox() {
    let error = list(Err(DomainError::new(ErrorKind::Unavailable, "disk full")))
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
