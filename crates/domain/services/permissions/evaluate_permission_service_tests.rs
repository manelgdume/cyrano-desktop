use super::*;
use crate::entities::PermissionRuleId;
use time::OffsetDateTime;
use uuid::Uuid;

const PLANNING_MODES: [AgentMode; 2] = [AgentMode::Ask, AgentMode::Plan];

fn rule(tool: &str, pattern: Option<&str>) -> PermissionRule {
    PermissionRule {
        id: PermissionRuleId(Uuid::nil()),
        tool: tool.into(),
        pattern: pattern.map(Into::into),
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

/// An agent that wants to edit a file, with the allowlist on and no rules.
fn edit_request() -> EvaluatePermissionServiceRequest<'static> {
    EvaluatePermissionServiceRequest {
        kind: ToolKind::Edit,
        tool: "edit_file",
        subject: "",
        mode: PermissionMode::Allowlist,
        agent_mode: AgentMode::Agent,
        role: AgentRole::Main,
        rules: &[],
    }
}

fn verdict(request: EvaluatePermissionServiceRequest<'_>) -> Verdict {
    EvaluatePermissionService::new().execute(request).verdict
}

#[test]
fn reads_are_always_allowed() {
    for mode in PermissionMode::ALL {
        let verdict = verdict(EvaluatePermissionServiceRequest {
            kind: ToolKind::Read,
            tool: "read_file",
            mode,
            agent_mode: AgentMode::Ask,
            ..edit_request()
        });

        assert_eq!(verdict, Verdict::Allow, "{mode:?}");
    }
}

#[test]
fn without_rules_the_mode_decides() {
    for (kind, mode, expected) in [
        (ToolKind::Edit, PermissionMode::AlwaysAsk, Verdict::Ask),
        (ToolKind::Edit, PermissionMode::Allowlist, Verdict::Ask),
        (ToolKind::Edit, PermissionMode::NeverAsk, Verdict::Allow),
        (ToolKind::Bash, PermissionMode::NeverAsk, Verdict::Allow),
        (ToolKind::Mcp, PermissionMode::NeverAsk, Verdict::Allow),
    ] {
        let verdict = verdict(EvaluatePermissionServiceRequest {
            kind,
            tool: "t",
            subject: "ls",
            mode,
            ..edit_request()
        });

        assert_eq!(verdict, expected, "{kind:?} with {mode:?}");
    }
}

#[test]
fn ask_and_plan_modes_ask_before_shell_and_plugin_tools_even_when_agents_never_ask() {
    let rules = [rule("bash", Some("git status"))];

    for agent_mode in PLANNING_MODES {
        for (kind, tool, subject, expected) in [
            (ToolKind::Bash, "bash", "rm README.md", Verdict::Ask),
            (ToolKind::Mcp, "github__create_issue", "", Verdict::Ask),
            (ToolKind::Bash, "bash", "git status", Verdict::Allow),
        ] {
            let verdict = verdict(EvaluatePermissionServiceRequest {
                kind,
                tool,
                subject,
                mode: PermissionMode::NeverAsk,
                agent_mode,
                rules: &rules,
                ..edit_request()
            });

            assert_eq!(verdict, expected, "{tool} {subject} in {agent_mode:?}");
        }
    }
}

#[test]
fn ask_and_plan_modes_refuse_edits_even_with_a_rule() {
    let rules = [rule("edit_file", None)];

    for agent_mode in PLANNING_MODES {
        let verdict = verdict(EvaluatePermissionServiceRequest {
            mode: PermissionMode::NeverAsk,
            agent_mode,
            rules: &rules,
            ..edit_request()
        });

        assert!(
            matches!(&verdict, Verdict::Deny(reason) if reason.contains("agent mode")),
            "{agent_mode:?}: {verdict:?}"
        );
    }
}

#[test]
fn bash_rules_match_by_prefix_without_chaining() {
    let rules = [rule("bash", Some("cargo test"))];

    for (command, expected) in [
        ("cargo test --all", Verdict::Allow),
        ("cargo test", Verdict::Allow),
        ("cargo testing", Verdict::Ask),
        ("cargo test && rm -rf /", Verdict::Ask),
        // PowerShell runs `(Ã¢â‚¬Â¦)` as a command, and a new line is a new command.
        ("cargo test (Remove-Item -Recurse C:\\x)", Verdict::Ask),
        ("cargo test \nrm -rf /", Verdict::Ask),
        ("cargo test \r\nrm -rf /", Verdict::Ask),
        ("cargo test @(Remove-Item x)", Verdict::Ask),
        ("cargo test & calc", Verdict::Ask),
        ("cargo test $env:HOME", Verdict::Ask),
        ("cargo test {Remove-Item x}", Verdict::Ask),
    ] {
        let verdict = verdict(EvaluatePermissionServiceRequest {
            kind: ToolKind::Bash,
            tool: "bash",
            subject: command,
            rules: &rules,
            ..edit_request()
        });

        assert_eq!(verdict, expected, "{command:?}");
    }
}

#[test]
fn a_rule_for_a_whole_tool_counts_only_with_the_allowlist() {
    let rules = [rule("edit_file", None)];

    for (mode, expected) in [
        (PermissionMode::Allowlist, Verdict::Allow),
        (PermissionMode::AlwaysAsk, Verdict::Ask),
    ] {
        let verdict = verdict(EvaluatePermissionServiceRequest {
            mode,
            rules: &rules,
            ..edit_request()
        });

        assert_eq!(verdict, expected, "{mode:?}");
    }
}

/// It is told what to do in the mode it is in.
#[test]
fn a_tool_of_another_mode_says_what_to_do_instead() {
    for (kind, tool, agent_mode, instead) in [
        (
            ToolKind::Plan,
            "present_plan",
            AgentMode::Agent,
            "Carry on with the task",
        ),
        (
            ToolKind::Edit,
            "edit_file",
            AgentMode::Ask,
            "describe the change instead",
        ),
    ] {
        let verdict = verdict(EvaluatePermissionServiceRequest {
            kind,
            tool,
            agent_mode,
            ..edit_request()
        });

        assert!(
            matches!(&verdict, Verdict::Deny(reason) if reason.contains(tool) && reason.contains(instead)),
            "{verdict:?}"
        );
    }
}

/// Its own calls are checked one by one.
#[test]
fn starting_a_subagent_never_asks() {
    for mode in PermissionMode::ALL {
        for agent_mode in AgentMode::ALL {
            let verdict = verdict(EvaluatePermissionServiceRequest {
                kind: ToolKind::Agent,
                tool: "spawn_agent",
                mode,
                agent_mode,
                ..edit_request()
            });

            assert_eq!(verdict, Verdict::Allow, "{mode:?}, {agent_mode:?}");
        }
    }
}

#[test]
fn a_subagent_is_refused_what_it_is_not_offered() {
    for (kind, tool, agent_mode) in [
        (ToolKind::Agent, "spawn_agent", AgentMode::Agent),
        (ToolKind::Bash, "bash", AgentMode::Ask),
    ] {
        let verdict = verdict(EvaluatePermissionServiceRequest {
            kind,
            tool,
            mode: PermissionMode::NeverAsk,
            agent_mode,
            role: AgentRole::Subagent,
            ..edit_request()
        });

        assert!(
            matches!(&verdict, Verdict::Deny(reason) if reason.contains(tool) && reason.contains("report")),
            "{verdict:?}"
        );
    }
}
