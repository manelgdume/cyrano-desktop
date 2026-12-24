use crate::entities::{AgentRunId, SessionId, ToolCallId};
use crate::value_objects::{ToolCallStatus, ToolKind};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;

/// One execution of a tool the model asked for. Shown as a ToolCard in the feed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: ToolCallId,
    pub session_id: SessionId,
    /// The run that made it.
    pub run_id: AgentRunId,
    /// Id the provider gave the call; ties it to its `ToolUse` / `ToolResult` blocks.
    pub tool_use_id: String,
    pub name: String,
    pub kind: ToolKind,
    pub input: Value,
    pub output: Option<String>,
    pub status: ToolCallStatus,
    /// Kind-specific details for the card: `{path, added, removed, diff}` for edits,
    /// `{exit_code}` for commands, `{matches}` for searches.
    pub meta: Value,
    pub started_at: OffsetDateTime,
    pub finished_at: Option<OffsetDateTime>,
}

impl ToolCall {
    /// Whether it changed files: an edit that went through, or a subagent that made any, however
    /// it ended.
    pub fn edited_files(&self) -> bool {
        match self.kind {
            ToolKind::Agent => self.meta["edited"] == true,
            _ => self.kind.is_edit() && self.status == ToolCallStatus::Done,
        }
    }

    /// Ends a call that will never finish, saying why. One that finished stays as it is.
    pub fn interrupt(&mut self, reason: &str, now: OffsetDateTime) {
        if self.status.is_final() {
            return;
        }
        self.status = ToolCallStatus::Error;
        self.output = Some(reason.to_string());
        self.finished_at = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use uuid::Uuid;

    const NOW: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;

    fn call(status: ToolCallStatus) -> ToolCall {
        ToolCall {
            id: ToolCallId(Uuid::nil()),
            session_id: SessionId(Uuid::nil()),
            run_id: AgentRunId(Uuid::nil()),
            tool_use_id: "toolu_1".into(),
            name: "run_bash".into(),
            kind: ToolKind::Bash,
            input: Value::Null,
            output: None,
            status,
            meta: Value::Null,
            started_at: NOW,
            finished_at: None,
        }
    }

    #[test]
    fn edits_that_went_through_and_subagents_that_edited_changed_files() {
        let edited = json!({"edited": true});
        for (kind, status, meta, expected) in [
            (ToolKind::Edit, ToolCallStatus::Done, Value::Null, true),
            (ToolKind::Edit, ToolCallStatus::Error, Value::Null, false),
            (ToolKind::Bash, ToolCallStatus::Done, Value::Null, false),
            (ToolKind::Agent, ToolCallStatus::Done, Value::Null, false),
            (ToolKind::Agent, ToolCallStatus::Error, edited, true),
        ] {
            let call = ToolCall {
                kind,
                meta,
                ..call(status)
            };

            assert_eq!(call.edited_files(), expected, "{kind:?}, {status:?}");
        }
    }

    #[test]
    fn an_open_call_that_is_interrupted_ends_with_the_reason() {
        for status in [
            ToolCallStatus::Pending,
            ToolCallStatus::AwaitingPermission,
            ToolCallStatus::Running,
        ] {
            let mut call = call(status);

            call.interrupt("The app closed.", NOW);

            assert_eq!(call.status, ToolCallStatus::Error, "{status:?}");
            assert_eq!(call.output.as_deref(), Some("The app closed."), "{status:?}");
            assert_eq!(call.finished_at, Some(NOW), "{status:?}");
        }
    }

    #[test]
    fn a_finished_call_is_not_interrupted() {
        let mut done = call(ToolCallStatus::Done);

        done.interrupt("The app closed.", NOW);

        assert_eq!(done, call(ToolCallStatus::Done));
    }
}
