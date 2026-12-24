use crate::entities::{AgentRunId, MessageId, SessionId};
use crate::exceptions::{AgentError, AgentResult};
use crate::value_objects::{AgentRunEnd, AgentRunState, SessionStatus};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// What a session's agent does with one prompt, from when it is sent until it ends. A session
/// has at most one that has not ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentRun {
    pub id: AgentRunId,
    pub session_id: SessionId,
    /// The prompt it answers.
    pub prompt_id: MessageId,
    pub state: AgentRunState,
    /// Tokens the conversation took in its last request (context meter).
    pub context_tokens: u64,
    pub created_at: OffsetDateTime,
    /// When it got a slot; `None` while it is queued.
    pub started_at: Option<OffsetDateTime>,
    /// Once it has ended, when it did.
    pub updated_at: OffsetDateTime,
}

impl AgentRun {
    /// A run that waits for a slot.
    pub fn new(
        id: AgentRunId,
        session_id: SessionId,
        prompt_id: MessageId,
        created_at: OffsetDateTime,
    ) -> Self {
        Self {
            id,
            session_id,
            prompt_id,
            state: AgentRunState::Queued,
            context_tokens: 0,
            created_at,
            started_at: None,
            updated_at: created_at,
        }
    }

    /// Queued, working or waiting for permission.
    pub fn is_active(&self) -> bool {
        !matches!(self.state, AgentRunState::Ended(_))
    }

    /// It has a slot.
    pub fn start(&mut self, now: OffsetDateTime) -> AgentResult<()> {
        if self.state != AgentRunState::Queued {
            return Err(self.refuse("start"));
        }
        self.started_at = Some(now);
        self.move_to(AgentRunState::Running, now);
        Ok(())
    }

    /// A tool call waits for the user's permission.
    pub fn ask_permission(&mut self, now: OffsetDateTime) -> AgentResult<()> {
        if self.state != AgentRunState::Running {
            return Err(self.refuse("ask for permission"));
        }
        self.move_to(AgentRunState::NeedsPermission, now);
        Ok(())
    }

    /// The user answered.
    pub fn resume(&mut self, now: OffsetDateTime) -> AgentResult<()> {
        if self.state != AgentRunState::NeedsPermission {
            return Err(self.refuse("resume"));
        }
        self.move_to(AgentRunState::Running, now);
        Ok(())
    }

    pub fn end(&mut self, end: AgentRunEnd, now: OffsetDateTime) -> AgentResult<()> {
        if !self.is_active() {
            return Err(self.refuse("end"));
        }
        self.move_to(AgentRunState::Ended(end), now);
        Ok(())
    }

    /// What it means for its session, when it is the last one.
    pub fn status(&self) -> SessionStatus {
        match &self.state {
            AgentRunState::Queued => SessionStatus::Queued,
            AgentRunState::Running => SessionStatus::Running,
            AgentRunState::NeedsPermission => SessionStatus::NeedsPermission,
            AgentRunState::Ended(end) => match end {
                AgentRunEnd::ReadyForReview => SessionStatus::Done,
                AgentRunEnd::Replied
                | AgentRunEnd::PlanPresented
                | AgentRunEnd::StepLimit
                | AgentRunEnd::OutputLimit
                | AgentRunEnd::Declined { .. } => SessionStatus::WaitingUser,
                AgentRunEnd::Stopped | AgentRunEnd::Interrupted | AgentRunEnd::Failed { .. } => {
                    SessionStatus::Stopped
                }
            },
        }
    }

    fn move_to(&mut self, state: AgentRunState, now: OffsetDateTime) {
        self.state = state;
        self.updated_at = now;
    }

    fn refuse(&self, action: &'static str) -> AgentError {
        AgentError::InvalidTransition {
            from: self.status(),
            action,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::Duration;
    use uuid::Uuid;

    const START: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;

    fn run(state: AgentRunState) -> AgentRun {
        AgentRun {
            state,
            ..AgentRun::new(
                AgentRunId(Uuid::nil()),
                SessionId(Uuid::nil()),
                MessageId(Uuid::nil()),
                START,
            )
        }
    }

    #[test]
    fn goes_from_the_queue_to_its_end_with_a_permission_on_the_way() {
        let mut run = run(AgentRunState::Queued);
        let at = |seconds| START + Duration::seconds(seconds);

        run.start(at(1)).unwrap();
        run.ask_permission(at(2)).unwrap();
        run.resume(at(3)).unwrap();
        run.end(AgentRunEnd::Replied, at(4)).unwrap();

        assert_eq!(run.state, AgentRunState::Ended(AgentRunEnd::Replied));
        assert_eq!((run.started_at, run.updated_at), (Some(at(1)), at(4)));
    }

    #[test]
    fn a_step_that_does_not_follow_is_refused_and_changes_nothing() {
        type Step = fn(&mut AgentRun) -> AgentResult<()>;
        let ended = AgentRunState::Ended(AgentRunEnd::Stopped);
        let cases: [(&str, AgentRunState, Step); 5] = [
            ("start", AgentRunState::Running, |run| run.start(START)),
            ("ask for permission", AgentRunState::Queued, |run| {
                run.ask_permission(START)
            }),
            ("resume", AgentRunState::Running, |run| run.resume(START)),
            ("start", ended.clone(), |run| run.start(START)),
            ("end", ended, |run| run.end(AgentRunEnd::Replied, START)),
        ];
        for (action, state, step) in cases {
            let mut run = run(state.clone());

            let error = step(&mut run).unwrap_err();

            assert_eq!(
                error,
                AgentError::InvalidTransition {
                    from: run.status(),
                    action
                }
            );
            assert_eq!(run.state, state, "{action}");
        }
    }

    #[test]
    fn a_run_that_has_not_ended_can_be_ended() {
        for state in [
            AgentRunState::Queued,
            AgentRunState::Running,
            AgentRunState::NeedsPermission,
        ] {
            let mut run = run(state.clone());
            assert!(run.is_active(), "{state:?}");

            run.end(AgentRunEnd::Stopped, START).unwrap();

            assert!(!run.is_active(), "{state:?}");
        }
    }

    #[test]
    fn how_it_ended_says_what_the_session_waits_for() {
        let cases = [
            (AgentRunEnd::Replied, SessionStatus::WaitingUser),
            (AgentRunEnd::ReadyForReview, SessionStatus::Done),
            (AgentRunEnd::PlanPresented, SessionStatus::WaitingUser),
            (AgentRunEnd::StepLimit, SessionStatus::WaitingUser),
            (AgentRunEnd::OutputLimit, SessionStatus::WaitingUser),
            (AgentRunEnd::Declined { reason: None }, SessionStatus::WaitingUser),
            (AgentRunEnd::Stopped, SessionStatus::Stopped),
            (AgentRunEnd::Interrupted, SessionStatus::Stopped),
            (
                AgentRunEnd::Failed {
                    message: "no key".into(),
                },
                SessionStatus::Stopped,
            ),
        ];
        for (end, status) in cases {
            assert_eq!(run(AgentRunState::Ended(end.clone())).status(), status, "{end:?}");
        }
    }
}
