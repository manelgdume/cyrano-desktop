use serde::{Deserialize, Serialize};
use std::fmt;

/// When the agent asks before acting, for every project (Settings › Permissions). Reading,
/// listing and searching never ask; what a mode may do at all is its
/// [`AgentMode`](crate::value_objects::AgentMode).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionMode {
    /// Every edit, command and plugin call waits for approval, allowlist or not.
    AlwaysAsk,
    /// Asks unless the call is on the allowlist ("Always allow").
    #[default]
    Allowlist,
    /// Runs everything without asking.
    NeverAsk,
}

impl PermissionMode {
    /// Every value, in declaration order.
    pub const ALL: [Self; 3] = [Self::AlwaysAsk, Self::Allowlist, Self::NeverAsk];

    /// Text it is stored and sent as.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AlwaysAsk => "always_ask",
            Self::Allowlist => "allowlist",
            Self::NeverAsk => "never_ask",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == text)
    }

    /// Its name in Settings › Permissions.
    pub fn label(self) -> &'static str {
        match self {
            Self::AlwaysAsk => "Always ask",
            Self::Allowlist => "Ask unless allowed",
            Self::NeverAsk => "Never ask",
        }
    }

    /// What it means for the user, under its name.
    pub fn description(self) -> &'static str {
        match self {
            Self::AlwaysAsk => {
                "Every edit, command and plugin tool waits for your approval, even if it is on the allowlist."
            }
            Self::Allowlist => {
                "Asks for anything that is not on the allowlist. “Always allow” on a request adds it."
            }
            Self::NeverAsk => {
                "Agents edit, run commands and use plugin tools without asking. Use it only where changes \
                 are easy to undo."
            }
        }
    }

    /// Whether it lets the agent act with nobody watching.
    pub fn is_risky(self) -> bool {
        self == Self::NeverAsk
    }

    /// What it means for the agent: the prompt's `{{permissions}}`.
    pub fn prompt_instructions(self) -> &'static str {
        match self {
            Self::AlwaysAsk => {
                "Edits, shell commands and plugin tools are shown to the user for approval before they run."
            }
            Self::Allowlist => {
                "Edits, shell commands and plugin tools are shown to the user for approval before they \
                 run, unless the user has always allowed them."
            }
            Self::NeverAsk => {
                "Edits, shell commands and plugin tools run without asking the user, so be careful \
                 with anything destructive or hard to undo."
            }
        }
    }
}

impl fmt::Display for PermissionMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mode_is_found_by_its_name() {
        for mode in PermissionMode::ALL {
            assert_eq!(PermissionMode::parse(mode.as_str()), Some(mode), "{mode:?}");
        }
    }
}
