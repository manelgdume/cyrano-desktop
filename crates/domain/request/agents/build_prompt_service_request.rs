use crate::entities::InstructionsFile;
use crate::entities::Message;
use crate::entities::Project;
use crate::entities::PromptAttachments;
use crate::entities::Skill;
use crate::entities::ToolSpec;
use crate::value_objects::AgentMode;
use crate::value_objects::AgentRole;
use crate::value_objects::Effort;
use crate::value_objects::ModelRef;
use crate::value_objects::PermissionMode;

pub struct BuildPromptServiceRequest<'a> {
    pub project: &'a Project,
    /// Directory the agent works in: the session's worktree, or the project root.
    pub workdir: &'a str,
    pub branch: Option<&'a str>,
    pub os: &'a str,
    pub permission_mode: PermissionMode,
    pub agent_mode: AgentMode,
    pub role: AgentRole,
    /// What the project tells its agents.
    pub instructions: &'a [InstructionsFile],
    pub skills: &'a [Skill],
    pub history: Vec<Message>,
    pub attachments: PromptAttachments,
    pub tools: Vec<ToolSpec>,
    pub model: ModelRef,
    pub effort: Effort,
    pub fast: bool,
    pub compact_at: Option<u64>,
    pub max_tokens: u32,
    /// The user's prompt for the mode; `None` uses the mode's default.
    pub custom_prompt: Option<&'a str>,
}
