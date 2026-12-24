//! Decides whether a tool call runs, asks the user, or is refused.

use crate::entities::PermissionRule;
use crate::request::EvaluatePermissionServiceRequest;
use crate::response::EvaluatePermissionServiceResponse;
use crate::value_objects::{AgentMode, AgentRole, PermissionMode, ToolKind, Verdict};

#[derive(Debug, Default, Clone, Copy)]
pub struct EvaluatePermissionService;

impl EvaluatePermissionService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, input: EvaluatePermissionServiceRequest<'_>) -> EvaluatePermissionServiceResponse {
        let EvaluatePermissionServiceRequest {
            kind,
            tool,
            subject,
            mode,
            agent_mode,
            role,
            rules,
        } = input;
        let verdict = if !agent_mode.offers(role, kind) {
            Self::denial(tool, agent_mode, role)
        } else if kind.never_asks() {
            Verdict::Allow
        } else {
            // Ask and plan modes do not change files: a shell command or plugin tool there
            // runs only by a rule or with the user's yes, even when agents never ask.
            let never_ask = mode == PermissionMode::NeverAsk && agent_mode == AgentMode::Agent;
            match mode {
                _ if never_ask => Verdict::Allow,
                PermissionMode::NeverAsk if Self::allowed_by_rule(rules, tool, kind, subject) => {
                    Verdict::Allow
                }
                PermissionMode::Allowlist if Self::allowed_by_rule(rules, tool, kind, subject) => {
                    Verdict::Allow
                }
                PermissionMode::NeverAsk | PermissionMode::Allowlist | PermissionMode::AlwaysAsk => {
                    Verdict::Ask
                }
            }
        };
        EvaluatePermissionServiceResponse { verdict }
    }

    /// The model called a tool it is not offered (it only sees those of its mode and role).
    fn denial(tool: &str, agent_mode: AgentMode, role: AgentRole) -> Verdict {
        if role == AgentRole::Subagent {
            return Verdict::Deny(format!(
                "`{tool}` is not available to this subagent. Carry on with the tools you have, and \
                 say in your report what is left to do."
            ));
        }
        let instead = if agent_mode == AgentMode::Agent {
            "Carry on with the task: in this mode nothing has to be approved first."
        } else {
            "Only agent mode changes files: describe the change instead, or ask the user to switch \
             to agent mode."
        };
        Verdict::Deny(format!(
            "`{tool}` is not available in {agent_mode} mode. {instead}"
        ))
    }

    /// An "always allow" rule for this tool; for shell commands, one whose pattern covers it.
    fn allowed_by_rule(rules: &[PermissionRule], tool: &str, kind: ToolKind, subject: &str) -> bool {
        rules.iter().any(|rule| {
            rule.tool == tool
                && match (&rule.pattern, kind) {
                    (Some(pattern), ToolKind::Bash) => Self::command_matches(subject, pattern),
                    _ => true,
                }
        })
    }

    /// Characters that let one command line run more than the command it starts with, in
    /// PowerShell or a POSIX shell: separators, pipes, redirections, sub-expressions
    /// (`(…)`, `$(…)`, `@(…)`, `{…}`) and variables. `@` alone stays (`npm i @scope/pkg`):
    /// its sub-expressions need a bracket.
    const SHELL_SYNTAX: &'static [char] = &[';', '&', '|', '`', '$', '(', ')', '{', '}', '<', '>'];

    /// `cargo test --all` matches `cargo test`, but `cargo testing` does not, and nothing
    /// chained after `&&`, `;` or `|` is covered.
    fn command_matches(command: &str, pattern: &str) -> bool {
        let command = command.trim();
        // A line break runs a second command; so does anything outside plain arguments.
        if command
            .chars()
            .any(|c| c.is_control() || Self::SHELL_SYNTAX.contains(&c))
        {
            return false;
        }
        command == pattern
            || command
                .strip_prefix(pattern)
                .is_some_and(|rest| rest.starts_with(' '))
    }
}

#[cfg(test)]
#[path = "evaluate_permission_service_tests.rs"]
mod tests;
