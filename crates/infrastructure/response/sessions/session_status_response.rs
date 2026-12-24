use cyrano_domain::value_objects::SessionStatus;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatusResponse {
    New,
    Queued,
    Running,
    WaitingUser,
    NeedsPermission,
    Done,
    Stopped,
}

impl From<SessionStatus> for SessionStatusResponse {
    fn from(status: SessionStatus) -> Self {
        match status {
            SessionStatus::New => Self::New,
            SessionStatus::Queued => Self::Queued,
            SessionStatus::Running => Self::Running,
            SessionStatus::WaitingUser => Self::WaitingUser,
            SessionStatus::NeedsPermission => Self::NeedsPermission,
            SessionStatus::Done => Self::Done,
            SessionStatus::Stopped => Self::Stopped,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_serialize_in_snake_case() {
        let json =
            serde_json::to_string(&SessionStatusResponse::from(SessionStatus::NeedsPermission)).unwrap();
        assert_eq!(json, "\"needs_permission\"");
    }
}
