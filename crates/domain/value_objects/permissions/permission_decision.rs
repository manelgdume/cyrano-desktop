use serde::{Deserialize, Serialize};
use std::fmt;

/// The user's answer on a PermissionCard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionDecision {
    Allow,
    /// "Always allow in this project": stores a [`crate::entities::PermissionRule`].
    AlwaysAllow,
    Deny,
}

impl PermissionDecision {
    /// Every value, in declaration order.
    pub const ALL: [Self; 3] = [Self::Allow, Self::AlwaysAllow, Self::Deny];

    /// Text it is stored and sent as.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::AlwaysAllow => "always_allow",
            Self::Deny => "deny",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == text)
    }

    pub fn allows(self) -> bool {
        self != Self::Deny
    }
}

impl fmt::Display for PermissionDecision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
