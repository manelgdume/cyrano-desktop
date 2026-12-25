use crate::request::ListToolSpecsServiceRequest;
use crate::response::ListToolSpecsServiceResponse;
use cyrano_domain::entities::ToolSpec;
use cyrano_domain::ports::{ListExternalTools, ListSkills};
use cyrano_domain::value_objects::{
    AgentMode, AgentRole, AgentTaskStatus, BuiltinTool, SkillUse, SubagentAccess, ToolKind,
};
use serde_json::{json, Value};
use std::sync::Arc;

/// What [`ListToolSpecsService`] needs.
pub struct ListToolSpecsServiceDeps {
    pub external: Arc<dyn ListExternalTools>,
    pub skills: Arc<dyn ListSkills>,
}

/// The tools an agent can call: the built-in ones plus those of the plugins that are on.
pub struct ListToolSpecsService {
    deps: ListToolSpecsServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ListToolSpecsService {
    pub fn new(deps: ListToolSpecsServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: ListToolSpecsServiceRequest) -> ListToolSpecsServiceResponse {
        let ListToolSpecsServiceRequest { agent_mode, role } = request;
        let mut specs = Self::builtin_specs(agent_mode, role);
        if !self.has_skills_to_read().await {
            specs.retain(|spec| spec.name != BuiltinTool::UseSkill.name());
        }
        if agent_mode.offers(role, ToolKind::Mcp) {
            specs.extend(self.deps.external.execute().await);
        }
        ListToolSpecsServiceResponse { specs }
    }
}

impl ListToolSpecsService {
    /// The others are in the prompt already.
    async fn has_skills_to_read(&self) -> bool {
        let skills = self.deps.skills.execute().await;
        skills.iter().any(|skill| skill.applies == SkillUse::WhenRelevant)
    }

    /// The built-in tools the session's mode offers an agent with that role.
    fn builtin_specs(mode: AgentMode, role: AgentRole) -> Vec<ToolSpec> {
        BuiltinTool::ALL
            .into_iter()
            .filter(|tool| mode.offers(role, tool.kind()))
            .map(|tool| ToolSpec {
                name: tool.name().into(),
                description: Self::description(tool).into(),
                input_schema: Self::input_schema(tool),
            })
            .collect()
    }

    /// What the model reads about a tool.
    fn description(tool: BuiltinTool) -> &'static str {
        match tool {
            BuiltinTool::ReadFile => {
                "Read a text file, or see a picture (PNG, JPEG, GIF, WebP). Text comes in numbered lines: use offset/limit for large files."
            },
            BuiltinTool::ListDir => "List the entries of a directory.",
            BuiltinTool::Glob => "Find files by glob pattern (e.g. `src/**/*.rs`). Honors .gitignore.",
            BuiltinTool::Grep => "Search file contents with a regular expression. Honors .gitignore.",
            BuiltinTool::EditFile => {
                "Replace text in a file. `old_string` must match exactly once unless `replace_all` is true. Read the file first."
            }
            BuiltinTool::WriteFile => "Create a file or overwrite it with the given content.",
            BuiltinTool::Bash => {
                "Run a shell command in the working directory (PowerShell on Windows, sh elsewhere) and return its output. For one that does not end by itself (a development server, a watcher) or that takes long, set `background` to true: it goes on while you work, until you stop it or your turn ends."
            }
            BuiltinTool::ReadCommandOutput => {
                "Read what a background command printed since you last read it, and whether it is still running."
            }
            BuiltinTool::StopCommand => "Stop a background command and all it started.",
            BuiltinTool::PresentPlan => {
                "Show the user the implementation plan, once the investigation is done. They review it and run it in agent mode. Call it once, then stop."
            }
            BuiltinTool::SpawnAgent => {
                "Give a task to a subagent, which works on it with a context of its own and answers with a report. Use it to look into several things at once, or to keep a long search out of this conversation; do small things yourself. Subagents with `read` access only read and search, and those called in the same reply work at the same time. With `edit` access (only in agent mode) a subagent changes files and runs commands in this same working directory, one at a time. It knows nothing of this conversation."
            }
            BuiltinTool::UseSkill => {
                "Read the instructions of one of your skills before the work it is for. With `file`, read one of the files that come with it."
            }
            BuiltinTool::UpdateTasks => {
                "Show the user the steps of your work. Use it when the work has three steps or more: call it once you know the steps, and again each time one starts or ends, with the whole list. Have only one step in progress, and mark each as done as soon as it is, not all at the end."
            }
        }
    }

    /// The arguments the model gives a tool.
    #[expect(clippy::too_many_lines, reason = "one arm for each tool")]
    fn input_schema(tool: BuiltinTool) -> Value {
        match tool {
            BuiltinTool::ReadFile => json!({"type": "object", "properties": {
                "path": {"type": "string", "description": "File path, relative to the working directory"},
                "offset": {"type": "integer", "description": "First line to read, from 1"},
                "limit": {"type": "integer", "description": "Number of lines to read"}
            }, "required": ["path"], "additionalProperties": false}),
            BuiltinTool::ListDir => json!({"type": "object", "properties": {
                "path": {"type": "string", "description": "Directory, relative to the working directory. Defaults to it."}
            }, "additionalProperties": false}),
            BuiltinTool::Glob => json!({"type": "object", "properties": {
                "pattern": {"type": "string"}
            }, "required": ["pattern"], "additionalProperties": false}),
            BuiltinTool::Grep => json!({"type": "object", "properties": {
                "pattern": {"type": "string", "description": "Regular expression"},
                "include": {"type": "string", "description": "Optional glob filter, e.g. `*.ts`"}
            }, "required": ["pattern"], "additionalProperties": false}),
            BuiltinTool::EditFile => json!({"type": "object", "properties": {
                "path": {"type": "string"},
                "old_string": {"type": "string"},
                "new_string": {"type": "string"},
                "replace_all": {"type": "boolean"}
            }, "required": ["path", "old_string", "new_string"], "additionalProperties": false}),
            BuiltinTool::WriteFile => json!({"type": "object", "properties": {
                "path": {"type": "string"},
                "content": {"type": "string"}
            }, "required": ["path", "content"], "additionalProperties": false}),
            BuiltinTool::Bash => json!({"type": "object", "properties": {
                "command": {"type": "string"},
                "timeout_ms": {"type": "integer", "description": "Default 120000, at most 600000. Background commands have none."},
                "background": {"type": "boolean", "description": "Go on without waiting for it to end. Gives the id to follow it with."}
            }, "required": ["command"], "additionalProperties": false}),
            BuiltinTool::ReadCommandOutput => json!({"type": "object", "properties": {
                "command_id": {"type": "integer"},
                "wait_ms": {"type": "integer", "description": "Let it go on for this long before reading, unless it ends first. Default 0, at most 300000."}
            }, "required": ["command_id"], "additionalProperties": false}),
            BuiltinTool::StopCommand => json!({"type": "object", "properties": {
                "command_id": {"type": "integer"}
            }, "required": ["command_id"], "additionalProperties": false}),
            BuiltinTool::PresentPlan => json!({"type": "object", "properties": {
                "plan": {"type": "string", "description": "Markdown: the goal, numbered steps naming the files and changes, and how to check the result"}
            }, "required": ["plan"], "additionalProperties": false}),
            BuiltinTool::SpawnAgent => json!({"type": "object", "properties": {
                "title": {"type": "string", "description": "What it does, in 3 to 6 words, for the user"},
                "task": {"type": "string", "description": "Everything it needs to know: the goal, the files and what to report"},
                "access": {"type": "string", "enum": SubagentAccess::ALL.map(SubagentAccess::as_str)}
            }, "required": ["title", "task", "access"], "additionalProperties": false}),
            BuiltinTool::UseSkill => json!({"type": "object", "properties": {
                "name": {"type": "string", "description": "The name of the skill"},
                "file": {"type": "string", "description": "A file of the skill, as its instructions name it. Leave it out for the instructions."}
            }, "required": ["name"], "additionalProperties": false}),
            BuiltinTool::UpdateTasks => json!({"type": "object", "properties": {
                "tasks": {"type": "array", "items": {"type": "object", "properties": {
                    "content": {"type": "string", "description": "The step in a few words, for the user, in their language"},
                    "status": {"type": "string", "enum": AgentTaskStatus::ALL.map(AgentTaskStatus::as_str)}
                }, "required": ["content", "status"], "additionalProperties": false}}
            }, "required": ["tasks"], "additionalProperties": false}),
        }
    }
}

#[cfg(test)]
#[path = "list_tool_specs_service_tests.rs"]
mod tests;
