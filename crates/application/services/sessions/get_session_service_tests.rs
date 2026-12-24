use super::*;
use cyrano_domain::entities::{ProjectId, Session, SessionId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::repositories::MockSessionRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));

fn session() -> Session {
    Session::new(SESSION, ProjectId(Uuid::nil()), OffsetDateTime::UNIX_EPOCH)
}

#[tokio::test]
async fn it_gives_the_session() {
    let mut sessions = MockSessionRepository::default();
    sessions
        .expect_get()
        .with(eq(SESSION))
        .times(1)
        .returning(|_| Ok(Some(session())));
    let service = GetSessionService::new(GetSessionServiceDeps {
        sessions: Arc::new(sessions),
    });

    let response = service
        .execute(GetSessionServiceRequest { id: SESSION })
        .await
        .unwrap();

    assert_eq!(response.session, session());
}

#[tokio::test]
async fn one_that_does_not_exist_is_not_found() {
    let mut sessions = MockSessionRepository::default();
    sessions.expect_get().times(1).returning(|_| Ok(None));
    let service = GetSessionService::new(GetSessionServiceDeps {
        sessions: Arc::new(sessions),
    });

    let error = service
        .execute(GetSessionServiceRequest { id: SESSION })
        .await
        .err()
        .unwrap();

    assert_eq!(error.kind, ErrorKind::NotFound);
}

#[tokio::test]
async fn a_storage_failure_is_passed_on() {
    let mut sessions = MockSessionRepository::default();
    sessions
        .expect_get()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));
    let service = GetSessionService::new(GetSessionServiceDeps {
        sessions: Arc::new(sessions),
    });

    let error = service
        .execute(GetSessionServiceRequest { id: SESSION })
        .await
        .err()
        .unwrap();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
