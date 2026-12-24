use serde::{Deserialize, Serialize};
use std::fmt;

/// Who wrote a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    User,
    Assistant,
}

impl Role {
    /// Every value, in declaration order.
    pub const ALL: [Self; 2] = [Self::User, Self::Assistant];

    /// Text it is stored and sent as.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == text)
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The database holds these names.
    #[test]
    fn stored_names_are_read_back() {
        for (value, stored) in [(Role::User, "user"), (Role::Assistant, "assistant")] {
            assert_eq!(value.as_str(), stored);
            assert_eq!(Role::parse(stored), Some(value), "{stored}");
        }
        assert_eq!(Role::parse("system"), None);
    }
}
