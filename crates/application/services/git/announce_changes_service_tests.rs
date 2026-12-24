use super::*;
use crate::request::GitTarget;
use cyrano_domain::entities::{ProjectId, SessionId};
use cyrano_domain::ports::MockEmitEvent;
use mockall::predicate::eq;
use uuid::Uuid;

#[test]
fn the_target_that_changed_is_announced() {
    let project_id = ProjectId(Uuid::from_u128(1));
    for session_id in [None, Some(SessionId(Uuid::from_u128(2)))] {
        let target = GitTarget {
            project_id,
            session_id,
        };
        let mut events = MockEmitEvent::default();
        events
            .expect_execute()
            .with(eq(DomainEvent::ChangesUpdated {
                project_id,
                session_id,
            }))
            .times(1)
            .return_const(());
        let service = AnnounceChangesService::new(AnnounceChangesServiceDeps {
            events: Arc::new(events),
        });

        service.execute(AnnounceChangesServiceRequest { target });
    }
}
