use serde::{Deserialize, Serialize};
use std::fmt;

/// Progress of one tool call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolCallStatus {
    Pending,
    AwaitingPermission,
    Running,
    Done,
    Error,
    Denied,
}

impl ToolCallStatus {
    /// Every value, in declaration order.
    pub const ALL: [Self; 6] = [
        Self::Pending,
        Self::AwaitingPermission,
        Self::Running,
        Self::Done,
        Self::Error,
        Self::Denied,
    ];

    /// Text it is stored and sent as.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::AwaitingPermission => "awaiting_permission",
            Self::Running => "running",
            Self::Done => "done",
            Self::Error => "error",
            Self::Denied => "denied",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == text)
    }

    pub fn is_final(self) -> bool {
        matches!(self, Self::Done | Self::Error | Self::Denied)
    }
}

impl fmt::Display for ToolCallStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_is_over_when_it_ran_failed_or_was_denied() {
        let over = ToolCallStatus::ALL.into_iter().filter(|status| status.is_final());

        assert_eq!(
            over.collect::<Vec<_>>(),
            [
                ToolCallStatus::Done,
                ToolCallStatus::Error,
                ToolCallStatus::Denied
            ]
        );
    }

    /// The database holds these names.
    #[test]
    fn stored_names_are_read_back() {
        for (value, stored) in [
            (ToolCallStatus::Pending, "pending"),
            (ToolCallStatus::AwaitingPermission, "awaiting_permission"),
            (ToolCallStatus::Running, "running"),
            (ToolCallStatus::Done, "done"),
            (ToolCallStatus::Error, "error"),
            (ToolCallStatus::Denied, "denied"),
        ] {
            assert_eq!(value.as_str(), stored);
            assert_eq!(ToolCallStatus::parse(stored), Some(value), "{stored}");
        }
        assert_eq!(ToolCallStatus::parse("finished"), None);
    }
}
