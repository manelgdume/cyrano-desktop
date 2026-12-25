use crate::value_objects::{AgentRole, ToolKind};
use serde::{Deserialize, Serialize};
use std::fmt;

/// What the agent is asked to do in a session, picked in the composer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentMode {
    /// Investigates and answers; never edits.
    Ask,
    /// Changes the code and says what changed and why.
    #[default]
    Agent,
    /// Investigates and proposes a plan, which the user then runs in agent mode.
    Plan,
}

impl AgentMode {
    /// Every value, in declaration order.
    pub const ALL: [Self; 3] = [Self::Ask, Self::Agent, Self::Plan];

    /// Text it is stored and sent as.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Agent => "agent",
            Self::Plan => "plan",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == text)
    }

    /// The prompt this mode starts with, before the user edits it. `{{name}}` marks a
    /// [`PromptVariable`](crate::value_objects::PromptVariable).
    pub fn default_prompt(self) -> String {
        let mode = match self {
            Self::Ask => {
                "## Mode: Ask\n\
                 The user wants an answer, not changes. Investigate the code and answer the question \
                 directly, citing the files and lines that support it. You cannot edit files. Use \
                 shell commands only to inspect (git log, running tests, listing dependencies), never \
                 to change files or install anything; the user approves each one. If the answer is a \
                 change, describe it and say that agent mode can make it."
            }
            Self::Agent => {
                "## Mode: Agent\n\
                 Make the change the user asked for. Keep it focused on the request, follow the \
                 project's conventions, and check your work (build, tests) when you can. {{permissions}}\n\n\
                 When you are done, end your turn with a short reply. If you were carrying out a plan \
                 (yours from plan mode, or one the user gave you), finish by explaining briefly what \
                 you did: the main changes, by file, and why, plus anything you could not check or \
                 that differs from the plan. If you need something from the user, end your turn with \
                 a question instead."
            }
            Self::Plan => {
                "## Mode: Plan\n\
                 The user wants a plan before any change. Investigate first: read the code involved, \
                 find where the change goes and what it affects. You cannot edit files, and shell \
                 commands are only for inspecting. If something important is ambiguous, ask the user \
                 before planning. Then call `present_plan` once with the plan in Markdown: the goal \
                 in one or two sentences, numbered steps that name the files and what changes in \
                 each, and how to check the result (tests, build). Keep it concrete enough to follow \
                 without redoing the investigation. The user reviews it and runs it in agent mode, so \
                 stop after presenting it.\n\n\
                 If the user asks for changes to a plan, investigate what the feedback needs, then \
                 call `present_plan` again with the whole revised plan (not only the changed steps), \
                 and say in one or two sentences what changed from the previous version."
            }
        };
        format!(
            "You are Cyrano, a coding agent working in the user's project \"{{{{project}}}}\".\n\n\
             Working directory: {{{{workdir}}}}\nGit branch: {{{{branch}}}}\nOperating system: {{{{os}}}}\n\n\
             Use the tools to read and search the code before you answer or change anything. \
             Paths may be relative to the working directory.\n\n{mode}{{{{skills}}}}"
        )
    }

    /// The tools of this mode. Reading, searching, shell commands (still under the
    /// permission rules) and plugin tools are in every mode; edits only in
    /// agent mode, `present_plan` only in plan mode, and the list of tasks only in agent mode.
    ///
    /// A subagent starts no others, and one that does not edit only reads and searches: several
    /// work at once, and none may change files or need the user.
    pub fn offers(self, role: AgentRole, kind: ToolKind) -> bool {
        match kind {
            ToolKind::Read | ToolKind::List | ToolKind::Search | ToolKind::Skill => true,
            ToolKind::Bash | ToolKind::Command | ToolKind::Mcp => {
                role == AgentRole::Main || self == Self::Agent
            }
            ToolKind::Edit | ToolKind::Write => self == Self::Agent,
            ToolKind::Plan => self == Self::Plan,
            ToolKind::Agent => role == AgentRole::Main,
            ToolKind::Tasks => role == AgentRole::Main && self == Self::Agent,
        }
    }
}

impl fmt::Display for AgentMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mode_reads_searches_and_runs_commands() {
        for mode in AgentMode::ALL {
            for kind in [ToolKind::Read, ToolKind::Search, ToolKind::Bash] {
                assert!(mode.offers(AgentRole::Main, kind), "{mode:?}: {kind:?}");
            }
        }
    }

    #[test]
    fn only_agent_mode_edits_and_only_plan_mode_presents_a_plan() {
        for mode in AgentMode::ALL {
            let offers = |kind| mode.offers(AgentRole::Main, kind);

            assert_eq!(offers(ToolKind::Edit), mode == AgentMode::Agent, "{mode:?}");
            assert_eq!(offers(ToolKind::Write), mode == AgentMode::Agent, "{mode:?}");
            assert_eq!(offers(ToolKind::Plan), mode == AgentMode::Plan, "{mode:?}");
        }
    }

    #[test]
    fn only_a_subagent_that_edits_gets_more_than_reading() {
        let offered = |mode: AgentMode| {
            let kinds = ToolKind::ALL.into_iter();
            kinds
                .filter(|kind| mode.offers(AgentRole::Subagent, *kind))
                .collect::<Vec<_>>()
        };
        let reading = [ToolKind::Read, ToolKind::List, ToolKind::Search];
        let editing = [ToolKind::Edit, ToolKind::Write, ToolKind::Bash, ToolKind::Mcp];
        let skill = [ToolKind::Skill];
        let command = [ToolKind::Command];

        assert_eq!(offered(AgentMode::Ask), [&reading[..], &skill].concat());
        assert_eq!(
            offered(AgentMode::Agent),
            [&reading[..], &editing, &skill, &command].concat()
        );
    }

    #[test]
    fn every_mode_is_found_by_its_name() {
        for mode in AgentMode::ALL {
            assert_eq!(AgentMode::parse(mode.as_str()), Some(mode), "{mode:?}");
        }
    }

    #[test]
    fn default_prompts_name_the_project_and_end_with_the_skills() {
        for mode in AgentMode::ALL {
            let prompt = mode.default_prompt();
            assert!(
                prompt.contains("{{project}}") && prompt.ends_with("{{skills}}"),
                "{mode:?}"
            );
        }
    }
}
