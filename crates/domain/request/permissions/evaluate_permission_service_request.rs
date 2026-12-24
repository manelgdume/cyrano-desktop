use crate::entities::PermissionRule;
use crate::value_objects::AgentMode;
use crate::value_objects::AgentRole;
use crate::value_objects::PermissionMode;
use crate::value_objects::ToolKind;

#[derive(Debug, Clone, Copy)]
pub struct EvaluatePermissionServiceRequest<'a> {
    pub kind: ToolKind,
    pub tool: &'a str,
    /// What a rule pattern matches: the command for `bash`, empty otherwise.
    pub subject: &'a str,
    pub mode: PermissionMode,
    /// Tools outside the agent mode are refused.
    pub agent_mode: AgentMode,
    /// So are those a subagent does not get.
    pub role: AgentRole,
    pub rules: &'a [PermissionRule],
}
