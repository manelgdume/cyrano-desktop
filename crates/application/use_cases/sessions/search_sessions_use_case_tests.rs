use super::*;
use crate::response::ListSessionOverviewsServiceResponse;
use crate::services::MockListSessionOverviewsService;
use cyrano_domain::entities::{ProjectId, Session, SessionId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::repositories::MockSessionRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

/// The higher the number, the later it was used.
fn session(number: u8, title: &str) -> Session {
    let id = SessionId(Uuid::from_u128(number.into()));
    let created_at = OffsetDateTime::UNIX_EPOCH;
    Session {
        title: title.into(),
        updated_at: created_at + Duration::hours(number.into()),
        ..Session::new(id, ProjectId(Uuid::nil()), created_at)
    }
}

/// The titles found among three sessions.
async fn search(sessions: MockSessionRepository, query: &str) -> Result<Vec<String>, DomainError> {
    let mut list_overviews = MockListSessionOverviewsService::default();
    list_overviews.expect_execute().times(1).returning(|| {
        let sessions = [
            session(1, "Fix the build"),
            session(3, "Login"),
            session(2, "Fix LOGIN page"),
        ];
        Ok(ListSessionOverviewsServiceResponse {
            sessions: sessions
                .map(|session| SessionOverview {
                    session,
                    last_run: None,
                })
                .to_vec(),
        })
    });
    let use_case = SearchSessionsUseCase::new(SearchSessionsUseCaseDeps {
        list_overviews: Arc::new(list_overviews),
        sessions: Arc::new(sessions),
    });
    let found = use_case
        .execute(SearchSessionsUseCaseRequest { query })
        .await?
        .sessions;
    Ok(found.into_iter().map(|entry| entry.session.title).collect())
}

#[tokio::test]
async fn titles_go_before_conversations_and_nothing_is_repeated() {
    let mut sessions = MockSessionRepository::default();
    sessions
        .expect_search()
        .with(eq("Login"), eq(50))
        .times(1)
        .returning(|_, _| Ok(vec![session(1, "Fix the build"), session(2, "Fix LOGIN page")]));

    let titles = search(sessions, "  Login ").await.unwrap();

    assert_eq!(titles, ["Login", "Fix LOGIN page", "Fix the build"]);
}

#[tokio::test]
async fn without_a_text_every_session_is_listed_latest_first() {
    for query in ["", "  "] {
        let titles = search(MockSessionRepository::default(), query).await.unwrap();

        assert_eq!(titles, ["Login", "Fix LOGIN page", "Fix the build"], "{query:?}");
    }
}

#[tokio::test]
async fn conversations_that_can_not_be_searched_are_an_error() {
    let mut sessions = MockSessionRepository::default();
    sessions
        .expect_search()
        .times(1)
        .returning(|_, _| Err(StorageError::unavailable("disk full")));

    let error = search(sessions, "Login").await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
