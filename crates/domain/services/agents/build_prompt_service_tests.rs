use super::*;
use crate::entities::{
    InstructionsFile, Message, MessageId, PluginId, Project, ProjectId, PromptAttachments, SessionId, Skill,
    ToolSpec,
};
use crate::value_objects::{AgentMode, AgentRole, Effort, ModelRef, PermissionMode, Role, SkillUse};
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

fn project() -> Project {
    Project::new(
        ProjectId(Uuid::nil()),
        "api",
        "/code/api",
        OffsetDateTime::UNIX_EPOCH,
    )
    .unwrap()
}

fn style_skill() -> Skill {
    Skill {
        id: PluginId(Uuid::nil()),
        name: "style".into(),
        description: "When you write code".into(),
        content: "Use tabs.".into(),
        applies: SkillUse::Always,
        files: vec![],
    }
}

fn request(project: &Project) -> BuildPromptServiceRequest<'_> {
    BuildPromptServiceRequest {
        project,
        workdir: "/code/api",
        branch: None,
        os: "linux",
        permission_mode: PermissionMode::NeverAsk,
        agent_mode: AgentMode::Agent,
        role: AgentRole::Main,
        instructions: &[],
        skills: &[],
        history: vec![],
        attachments: PromptAttachments::default(),
        tools: vec![],
        model: ModelRef::new("anthropic", "claude-opus-5-5"),
        effort: Effort::High,
        fast: false,
        compact_at: None,
        max_tokens: 1000,
        custom_prompt: None,
    }
}

fn system_prompt(request: BuildPromptServiceRequest<'_>) -> String {
    BuildPromptService::new().execute(request).request.system
}

#[test]
fn the_prompt_carries_project_mode_and_skills() {
    let system = system_prompt(BuildPromptServiceRequest {
        branch: Some("agent/x"),
        skills: &[style_skill()],
        ..request(&project())
    });

    for part in [
        "\"api\"",
        "run without asking",
        "agent/x",
        "Use tabs.",
        "carrying out a plan",
    ] {
        assert!(system.contains(part), "{part}");
    }
}

#[test]
fn ask_and_plan_modes_say_what_to_end_with() {
    let project = project();
    let system = |agent_mode| {
        system_prompt(BuildPromptServiceRequest {
            agent_mode,
            ..request(&project)
        })
    };

    let ask = system(AgentMode::Ask);
    let plan = system(AgentMode::Plan);

    assert!(ask.contains("Mode: Ask") && !ask.contains("carrying out a plan"));
    assert!(plan.contains("present_plan") && !plan.contains("carrying out a plan"));
    assert!(plan.contains("whole revised plan"));
}

#[test]
fn skills_go_where_the_prompt_asks_for_them() {
    let system = system_prompt(BuildPromptServiceRequest {
        skills: &[style_skill()],
        custom_prompt: Some("Follow this:{{skills}}\n\nWork in {{workdir}}."),
        ..request(&project())
    });

    assert_eq!(
        system,
        "Follow this:\n\n## Skill: style\nUse tabs.\n\nWork in /code/api."
    );
}

/// Whole, they would be paid for in every call.
#[test]
fn a_skill_for_when_it_is_relevant_is_only_named() {
    let when_relevant = Skill {
        name: "pdf".into(),
        description: "When there is a PDF".into(),
        content: "Run extract.py".into(),
        applies: SkillUse::WhenRelevant,
        ..style_skill()
    };
    let system = system_prompt(BuildPromptServiceRequest {
        skills: &[when_relevant, style_skill()],
        custom_prompt: Some("Work.{{skills}}"),
        ..request(&project())
    });

    assert!(system.starts_with("Work.\n\n## Skill: style\nUse tabs.\n\n## Skills\n"));
    assert!(system.contains("`use_skill`"));
    assert!(system.ends_with("\n- pdf: When there is a PDF"));
    assert!(!system.contains("extract.py"));
}

#[test]
fn a_custom_prompt_gets_its_variables_and_the_skills() {
    let system = system_prompt(BuildPromptServiceRequest {
        permission_mode: PermissionMode::AlwaysAsk,
        skills: &[style_skill()],
        custom_prompt: Some("Work on {{project}} ({{branch}}, {{os}}). {{permissions}} {{unknown}}"),
        ..request(&project())
    });

    assert!(system.starts_with("Work on api (none, linux). Edits, shell commands"));
    assert!(system.contains("{{unknown}}"));
    assert!(system.ends_with("## Skill: style\nUse tabs."));
}

#[test]
fn the_rest_of_the_request_goes_as_it_came() {
    let message = Message {
        id: MessageId(Uuid::nil()),
        session_id: SessionId(Uuid::nil()),
        role: Role::User,
        blocks: Vec::new(),
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    };
    let tool = ToolSpec {
        name: "bash".into(),
        description: "Run a command".into(),
        input_schema: Value::Null,
    };

    let response = BuildPromptService::new().execute(BuildPromptServiceRequest {
        history: vec![message.clone()],
        tools: vec![tool.clone()],
        fast: true,
        compact_at: Some(100_000),
        custom_prompt: Some("Be brief."),
        ..request(&project())
    });

    assert_eq!(
        response.request,
        LlmRequest {
            model: ModelRef::new("anthropic", "claude-opus-5-5"),
            system: "Be brief.".into(),
            messages: vec![message],
            attachments: PromptAttachments::default(),
            tools: vec![tool],
            max_tokens: 1000,
            effort: Effort::High,
            fast: true,
            compact_at: Some(100_000),
        }
    );
}

#[test]
fn a_subagent_is_told_it_is_one_even_with_a_prompt_of_the_users() {
    for (role, told) in [(AgentRole::Main, false), (AgentRole::Subagent, true)] {
        let system = system_prompt(BuildPromptServiceRequest {
            role,
            custom_prompt: Some("Be brief."),
            ..request(&project())
        });

        assert!(system.starts_with("Be brief."), "{role:?}");
        assert_eq!(system.contains("You are a subagent"), told, "{role:?}");
    }
}

/// Even when the user wrote the prompt of the mode.
#[test]
fn what_the_project_says_goes_after_the_prompt_and_before_what_a_subagent_has_to_know() {
    let instructions = [InstructionsFile {
        name: "AGENTS.md".into(),
        content: "Use pnpm.".into(),
    }];

    let system = system_prompt(BuildPromptServiceRequest {
        instructions: &instructions,
        role: AgentRole::Subagent,
        custom_prompt: Some("Be brief."),
        ..request(&project())
    });

    let at = |text: &str| system.find(text).unwrap_or_else(|| panic!("{text}: {system}"));
    assert_eq!(at("Be brief."), 0);
    assert!(at("<instructions file=\"AGENTS.md\">\nUse pnpm.\n") < at("## You are a subagent"));
}
