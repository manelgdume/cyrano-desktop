use serde::{Deserialize, Serialize};
use std::fmt;

/// What a tool does, as far as permissions and the ToolCards are concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolKind {
    Read,
    List,
    Search,
    Edit,
    Write,
    Bash,
    Mcp,
    /// Shows a plan to the user (plan mode).
    Plan,
    /// Gives a task to a subagent.
    Agent,
    /// Reads the instructions of a skill.
    Skill,
    /// Follows a background command that `bash` started.
    Command,
    /// Tells the user the steps of the work.
    Tasks,
}

impl ToolKind {
    /// Every value, in declaration order.
    pub const ALL: [Self; 12] = [
        Self::Read,
        Self::List,
        Self::Search,
        Self::Edit,
        Self::Write,
        Self::Bash,
        Self::Mcp,
        Self::Plan,
        Self::Agent,
        Self::Skill,
        Self::Command,
        Self::Tasks,
    ];

    /// Text it is stored and sent as.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::List => "list",
            Self::Search => "search",
            Self::Edit => "edit",
            Self::Write => "write",
            Self::Bash => "bash",
            Self::Mcp => "mcp",
            Self::Plan => "plan",
            Self::Agent => "agent",
            Self::Skill => "skill",
            Self::Command => "command",
            Self::Tasks => "tasks",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == text)
    }

    /// Tools that run without asking: those that change nothing, those that follow a command that
    /// was allowed to start, and the one that starts a subagent, whose own calls are checked one
    /// by one.
    pub fn never_asks(self) -> bool {
        matches!(
            self,
            Self::Read
                | Self::List
                | Self::Search
                | Self::Plan
                | Self::Agent
                | Self::Skill
                | Self::Command
                | Self::Tasks
        )
    }

    /// Tools that change files in the workspace.
    pub fn is_edit(self) -> bool {
        matches!(self, Self::Edit | Self::Write)
    }

    /// Tools after which the workspace may be different: the edits, and any shell command.
    pub fn may_change_files(self) -> bool {
        self.is_edit() || self == Self::Bash
    }
}

impl fmt::Display for ToolKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_and_shell_commands_may_change_files() {
        let changing = ToolKind::ALL.into_iter().filter(|kind| kind.may_change_files());
        assert_eq!(
            changing.collect::<Vec<_>>(),
            [ToolKind::Edit, ToolKind::Write, ToolKind::Bash]
        );
    }

    /// The database holds these names.
    #[test]
    fn stored_names_are_read_back() {
        for (value, stored) in [
            (ToolKind::Read, "read"),
            (ToolKind::List, "list"),
            (ToolKind::Search, "search"),
            (ToolKind::Edit, "edit"),
            (ToolKind::Write, "write"),
            (ToolKind::Bash, "bash"),
            (ToolKind::Mcp, "mcp"),
            (ToolKind::Plan, "plan"),
            (ToolKind::Agent, "agent"),
            (ToolKind::Skill, "skill"),
            (ToolKind::Command, "command"),
            (ToolKind::Tasks, "tasks"),
        ] {
            assert_eq!(value.as_str(), stored);
            assert_eq!(ToolKind::parse(stored), Some(value), "{stored}");
        }
        assert_eq!(ToolKind::parse("unknown"), None);
    }
}
