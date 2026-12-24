use super::*;
use crate::response::ListSessionOverviewsServiceResponse;
use crate::services::MockListSessionOverviewsService;
use cyrano_domain::entities::{ProjectId, Session, SessionId, SessionOverview};
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

async fn list(
    listed: Result<Vec<SessionOverview>, DomainError>,
) -> Result<Vec<SessionOverview>, DomainError> {
    let mut list_overviews = MockListSessionOverviewsService::default();
    list_overviews
        .expect_execute()
        .times(1)
        .return_once(|| listed.map(|sessions| ListSessionOverviewsServiceResponse { sessions }));
    let use_case = ListSessionsUseCase::new(ListSessionsUseCaseDeps {
        list_overviews: Arc::new(list_overviews),
    });
    Ok(use_case.execute().await?.sessions)
}

#[tokio::test]
async fn it_gives_the_sessions_in_their_order() {
    let listed = [2, 1].map(|number| SessionOverview {
        session: Session::new(
            SessionId(Uuid::from_u128(number)),
            ProjectId(Uuid::nil()),
            OffsetDateTime::UNIX_EPOCH,
        ),
        last_run: None,
    });

    let sessions = list(Ok(listed.to_vec())).await;

    assert_eq!(sessions, Ok(listed.to_vec()));
}

#[tokio::test]
async fn a_failure_is_passed_on() {
    let error = list(Err(DomainError::new(ErrorKind::Unavailable, "disk full")))
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
