use crate::entities::{MessageId, SessionId};

/// Name of a checkpoint: the files of a session's worktree at a point of its conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointName(String);

impl CheckpointName {
    /// Git refs the checkpoints are kept under.
    pub const REF_PREFIX: &'static str = "refs/cyrano/checkpoints/";

    /// The files just before the agent ran the user's message.
    pub fn before_message(session: SessionId, message: MessageId) -> Self {
        Self(format!("{session}/{message}"))
    }

    /// The files when the agent was done with the user's message.
    pub fn after_message(session: SessionId, message: MessageId) -> Self {
        Self(format!("{session}/{message}-after"))
    }

    /// The files of `session` when `fork` was made from it.
    pub fn for_fork(session: SessionId, fork: SessionId) -> Self {
        Self(format!("{session}/fork-{fork}"))
    }

    /// What every checkpoint of `session` starts with.
    pub fn session_prefix(session: SessionId) -> String {
        format!("{session}/")
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The commit the checkpoint was taken on: where a fork's branch starts.
    pub fn base_revision(&self) -> String {
        format!("{}{}^", Self::REF_PREFIX, self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn checkpoints_of_a_session_share_its_prefix() {
        let session_id = SessionId(Uuid::from_u128(1));
        let prefix = CheckpointName::session_prefix(session_id);

        assert!(
            CheckpointName::before_message(session_id, MessageId(Uuid::from_u128(2)))
                .as_str()
                .starts_with(&prefix)
        );
        assert!(
            CheckpointName::after_message(session_id, MessageId(Uuid::from_u128(2)))
                .as_str()
                .starts_with(&prefix)
        );
        assert!(
            CheckpointName::for_fork(session_id, SessionId(Uuid::from_u128(3)))
                .as_str()
                .starts_with(&prefix)
        );
    }
}
