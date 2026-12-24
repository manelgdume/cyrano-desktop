use super::*;
use crate::entities::{AgentRun, AgentRunId, MessageId, ProjectId, Session, SessionId, SessionOverview};
use crate::value_objects::{AgentRunEnd, AgentRunState};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const DONE: AgentRunState = AgentRunState::Ended(AgentRunEnd::ReadyForReview);
const REPLIED: AgentRunState = AgentRunState::Ended(AgentRunEnd::Replied);

/// A session whose agent last changed these seconds ago.
fn agent(number: u128, state: AgentRunState, age: i64) -> SessionOverview {
    let session = Session::new(
        SessionId(Uuid::from_u128(number)),
        ProjectId(Uuid::nil()),
        OffsetDateTime::UNIX_EPOCH,
    );
    let now = OffsetDateTime::UNIX_EPOCH + Duration::seconds(100 - age);
    let run = AgentRun::new(AgentRunId(Uuid::nil()), session.id, MessageId(Uuid::nil()), now);
    SessionOverview {
        session,
        last_run: Some(AgentRun { state, ..run }),
    }
}

/// The numbers of the sessions in the Inbox, in order.
fn inbox(sessions: Vec<SessionOverview>) -> Vec<u128> {
    let service = GetInboxPriorityService::new();
    let response = service.execute(GetInboxPriorityServiceRequest { sessions });
    let numbers = response.sessions.iter().map(|entry| entry.session.id.0.as_u128());
    numbers.collect()
}

#[test]
fn permission_requests_go_first_then_questions_then_finished_work() {
    let sessions = vec![
        agent(1, DONE, 0),
        agent(2, REPLIED, 0),
        agent(3, AgentRunState::NeedsPermission, 9),
    ];

    let inbox = inbox(sessions);

    assert_eq!(inbox, [3, 2, 1]);
}

#[test]
fn of_the_same_kind_the_newest_goes_first() {
    let sessions = vec![agent(1, REPLIED, 5), agent(2, REPLIED, 1)];

    let inbox = inbox(sessions);

    assert_eq!(inbox, [2, 1]);
}

#[test]
fn what_does_not_need_the_user_is_left_out() {
    let mut archived = agent(1, DONE, 0);
    archived.session.archived = true;
    let mut new = agent(2, DONE, 0);
    new.last_run = None;
    let sessions = vec![
        archived,
        new,
        agent(3, AgentRunState::Queued, 0),
        agent(4, AgentRunState::Running, 0),
        agent(5, AgentRunState::Ended(AgentRunEnd::Stopped), 0),
    ];

    let inbox = inbox(sessions);

    assert_eq!(inbox, []);
}
