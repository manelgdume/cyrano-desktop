use crate::entities::{AgentRun, Session};
use crate::value_objects::SessionStatus;
use time::OffsetDateTime;

/// A session and its last run, which says what the session is doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionOverview {
    pub session: Session,
    /// `None` until it gets a prompt.
    pub last_run: Option<AgentRun>,
}

impl SessionOverview {
    pub fn status(&self) -> SessionStatus {
        self.last_run
            .as_ref()
            .map_or(SessionStatus::New, AgentRun::status)
    }

    /// When the session or its agent last changed.
    pub fn updated_at(&self) -> OffsetDateTime {
        let session = self.session.updated_at;
        self.last_run
            .as_ref()
            .map_or(session, |run| run.updated_at.max(session))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{AgentRunId, MessageId, ProjectId, SessionId};
    use time::Duration;
    use uuid::Uuid;

    fn session() -> Session {
        Session::new(
            SessionId(Uuid::nil()),
            ProjectId(Uuid::nil()),
            OffsetDateTime::UNIX_EPOCH,
        )
    }

    #[test]
    fn a_session_without_runs_has_not_started() {
        let overview = SessionOverview {
            session: session(),
            last_run: None,
        };

        assert_eq!(overview.status(), SessionStatus::New);
        assert_eq!(overview.updated_at(), OffsetDateTime::UNIX_EPOCH);
    }

    #[test]
    fn the_last_run_says_the_status_and_counts_as_activity() {
        let later = OffsetDateTime::UNIX_EPOCH + Duration::hours(1);
        let session = session();
        let run = AgentRun::new(AgentRunId(Uuid::nil()), session.id, MessageId(Uuid::nil()), later);
        let overview = SessionOverview {
            session,
            last_run: Some(run),
        };

        assert_eq!(overview.status(), SessionStatus::Queued);
        assert_eq!(overview.updated_at(), later);
    }
}
