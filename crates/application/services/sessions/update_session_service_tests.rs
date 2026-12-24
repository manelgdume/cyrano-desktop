use super::*;
use cyrano_domain::entities::{ProjectId, Session, SessionId};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::ports::{MockCurrentTime, MockEmitEvent};
use cyrano_domain::repositories::MockSessionRepository;
use cyrano_domain::value_objects::SessionChanges;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const LATER: OffsetDateTime = OffsetDateTime::UNIX_EPOCH.saturating_add(Duration::HOUR);

fn renamed() -> Session {
    Session {
        title: "Login".into(),
        ..Session::new(SESSION, ProjectId(Uuid::nil()), LATER)
    }
}

/// Renames `SESSION` at `LATER`, when the repository answers this.
async fn rename(
    stored: StorageResult<Option<Session>>,
    events: MockEmitEvent,
) -> Result<Session, DomainError> {
    let changes = SessionChanges {
        title: Some("Login".into()),
        ..SessionChanges::default()
    };
    let mut sessions = MockSessionRepository::default();
    sessions
        .expect_update()
        .with(eq(SESSION), eq(changes.clone()), eq(LATER))
        .times(1)
        .return_const(stored);
    let mut clock = MockCurrentTime::default();
    clock.expect_execute().return_const(LATER);
    let service = UpdateSessionService::new(UpdateSessionServiceDeps {
        sessions: Arc::new(sessions),
        events: Arc::new(events),
        clock: Arc::new(clock),
    });
    let request = UpdateSessionServiceRequest {
        session_id: SESSION,
        changes,
    };
    Ok(service.execute(request).await?.session)
}

#[tokio::test]
async fn the_session_is_changed_and_shown_as_it_is_stored() {
    let mut events = MockEmitEvent::default();
    events
        .expect_execute()
        .with(eq(DomainEvent::SessionUpdated(renamed())))
        .times(1)
        .return_const(());

    let updated = rename(Ok(Some(renamed())), events).await;

    assert_eq!(updated, Ok(renamed()));
}

#[tokio::test]
async fn a_change_that_is_not_stored_is_not_shown() {
    for (stored, expected) in [
        (Ok(None), ErrorKind::NotFound),
        (
            Err(StorageError::unavailable("disk full")),
            ErrorKind::Unavailable,
        ),
    ] {
        let error = rename(stored, MockEmitEvent::default()).await.unwrap_err();

        assert_eq!(error.kind, expected);
    }
}
