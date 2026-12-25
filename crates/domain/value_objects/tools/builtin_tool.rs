use crate::value_objects::ToolKind;

/// The tools the app itself gives the model; any other name is a plugin's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinTool {
    ReadFile,
    ListDir,
    Glob,
    Grep,
    EditFile,
    WriteFile,
    Bash,
    /// Reads what a background command printed.
    ReadCommandOutput,
    /// Ends a background command.
    StopCommand,
    /// Shows a plan to the user (plan mode).
    PresentPlan,
    /// Gives a task to a subagent and brings back its report.
    SpawnAgent,
    /// Reads a skill, or one of its files.
    UseSkill,
    /// Tells the user the steps of the work and where it is.
    UpdateTasks,
}

impl BuiltinTool {
    /// Every tool, in the order the model sees them.
    pub const ALL: [Self; 13] = [
        Self::ReadFile,
        Self::ListDir,
        Self::Glob,
        Self::Grep,
        Self::EditFile,
        Self::WriteFile,
        Self::Bash,
        Self::ReadCommandOutput,
        Self::StopCommand,
        Self::PresentPlan,
        Self::SpawnAgent,
        Self::UseSkill,
        Self::UpdateTasks,
    ];

    /// Name the model calls it by; also what permission rules and hook matchers are stored with.
    pub fn name(self) -> &'static str {
        match self {
            Self::ReadFile => "read_file",
            Self::ListDir => "list_dir",
            Self::Glob => "glob",
            Self::Grep => "grep",
            Self::EditFile => "edit_file",
            Self::WriteFile => "write_file",
            Self::Bash => "bash",
            Self::ReadCommandOutput => "read_command_output",
            Self::StopCommand => "stop_command",
            Self::PresentPlan => "present_plan",
            Self::SpawnAgent => "spawn_agent",
            Self::UseSkill => "use_skill",
            Self::UpdateTasks => "update_tasks",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tool| tool.name() == name)
    }

    pub fn kind(self) -> ToolKind {
        match self {
            Self::ReadFile => ToolKind::Read,
            Self::ListDir => ToolKind::List,
            Self::Glob | Self::Grep => ToolKind::Search,
            Self::EditFile => ToolKind::Edit,
            Self::WriteFile => ToolKind::Write,
            Self::Bash => ToolKind::Bash,
            Self::ReadCommandOutput | Self::StopCommand => ToolKind::Command,
            Self::PresentPlan => ToolKind::Plan,
            Self::SpawnAgent => ToolKind::Agent,
            Self::UseSkill => ToolKind::Skill,
            Self::UpdateTasks => ToolKind::Tasks,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_is_found_by_its_name() {
        for tool in BuiltinTool::ALL {
            assert_eq!(BuiltinTool::parse(tool.name()), Some(tool), "{tool:?}");
        }
        assert_eq!(BuiltinTool::parse("mcp__github__list_issues"), None);
    }
}
