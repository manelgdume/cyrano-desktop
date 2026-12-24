use serde::{Deserialize, Serialize};
use std::fmt;

/// A `{{name}}` an agent mode's prompt can use; each session fills it in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptVariable {
    Project,
    Workdir,
    Branch,
    Os,
    Permissions,
    Skills,
}

impl PromptVariable {
    /// Every value, in declaration order.
    pub const ALL: [Self; 6] = [
        Self::Project,
        Self::Workdir,
        Self::Branch,
        Self::Os,
        Self::Permissions,
        Self::Skills,
    ];

    /// The name inside the braces.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Workdir => "workdir",
            Self::Branch => "branch",
            Self::Os => "os",
            Self::Permissions => "permissions",
            Self::Skills => "skills",
        }
    }

    /// How it is written in a prompt: `{{project}}`.
    pub fn placeholder(self) -> String {
        format!("{{{{{}}}}}", self.as_str())
    }

    /// What it becomes, for the editor.
    pub fn description(self) -> &'static str {
        match self {
            Self::Project => "Name of the project the session works in.",
            Self::Workdir => "Directory the agent works in: its worktree, or the project folder.",
            Self::Branch => "Git branch of the session, or \"none\" outside git.",
            Self::Os => "Operating system: windows, macos or linux.",
            Self::Permissions => "What needs your approval under the current permission mode.",
            Self::Skills => {
                "Instructions of the enabled skill plugins. Added at the end if the prompt leaves it out."
            }
        }
    }
}

impl fmt::Display for PromptVariable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_use_double_braces() {
        assert_eq!(PromptVariable::Project.placeholder(), "{{project}}");
    }
}
