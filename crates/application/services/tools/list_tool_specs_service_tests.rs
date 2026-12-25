use super::*;
use cyrano_domain::entities::{PluginId, Skill};
use cyrano_domain::ports::{MockListExternalTools, MockListSkills};
use uuid::Uuid;

fn plugin_tool() -> ToolSpec {
    ToolSpec {
        name: "mcp__github__search".into(),
        description: "Search issues".into(),
        input_schema: json!({"type": "object"}),
    }
}

/// One skill, used like this.
fn skills(applies: SkillUse) -> MockListSkills {
    let mut skills = MockListSkills::default();
    skills.expect_execute().times(1).returning(move || {
        vec![Skill {
            id: PluginId(Uuid::nil()),
            name: "pdf".into(),
            description: "For PDFs".into(),
            content: "Run it.".into(),
            applies,
            files: vec![],
        }]
    });
    skills
}

/// The tools of a session in this mode, whose plugins give these.
async fn list(agent_mode: AgentMode, of_plugins: Vec<ToolSpec>) -> Vec<ToolSpec> {
    let mut external = MockListExternalTools::default();
    external.expect_execute().times(1).return_const(of_plugins);
    let service = ListToolSpecsService::new(ListToolSpecsServiceDeps {
        external: Arc::new(external),
        skills: Arc::new(skills(SkillUse::WhenRelevant)),
    });
    let response = service
        .execute(ListToolSpecsServiceRequest {
            agent_mode,
            role: AgentRole::Main,
        })
        .await;
    response.specs
}

#[tokio::test]
async fn each_mode_gets_its_tools() {
    let ask = [
        "read_file",
        "list_dir",
        "glob",
        "grep",
        "bash",
        "read_command_output",
        "stop_command",
        "spawn_agent",
        "use_skill",
    ];
    let plan = [
        "read_file",
        "list_dir",
        "glob",
        "grep",
        "bash",
        "read_command_output",
        "stop_command",
        "present_plan",
        "spawn_agent",
        "use_skill",
    ];
    let agent = [
        "read_file",
        "list_dir",
        "glob",
        "grep",
        "edit_file",
        "write_file",
        "bash",
        "read_command_output",
        "stop_command",
        "spawn_agent",
        "use_skill",
        "update_tasks",
    ];
    for (mode, expected) in [
        (AgentMode::Ask, &ask[..]),
        (AgentMode::Plan, &plan),
        (AgentMode::Agent, &agent),
    ] {
        let specs = list(mode, Vec::new()).await;

        let names: Vec<_> = specs.iter().map(|spec| spec.name.as_str()).collect();
        assert_eq!(names, expected, "{mode:?}");
    }
}

#[tokio::test]
async fn the_tools_of_the_sessions_plugins_go_last() {
    let specs = list(AgentMode::Ask, vec![plugin_tool()]).await;

    assert_eq!(specs.last(), Some(&plugin_tool()));
}

/// A provider refuses the whole request over one bad schema.
#[tokio::test]
async fn every_required_argument_is_described() {
    let specs = [
        list(AgentMode::Agent, Vec::new()).await,
        list(AgentMode::Plan, Vec::new()).await,
    ]
    .concat();

    for ToolSpec {
        name, input_schema, ..
    } in specs
    {
        assert_eq!(input_schema["type"], "object", "{name}");
        for argument in input_schema["required"].as_array().into_iter().flatten() {
            let argument = argument.as_str().unwrap();
            assert!(
                input_schema["properties"][argument].is_object(),
                "{name}: {argument}"
            );
        }
    }
}

/// So several can work at once without asking for anything. The plugins are not even connected, and
/// there is no skill left to read: the only one is in the prompt.
#[tokio::test]
async fn a_subagent_in_ask_mode_only_reads_and_searches() {
    let service = ListToolSpecsService::new(ListToolSpecsServiceDeps {
        external: Arc::new(MockListExternalTools::default()),
        skills: Arc::new(skills(SkillUse::Always)),
    });

    let response = service
        .execute(ListToolSpecsServiceRequest {
            agent_mode: AgentMode::Ask,
            role: AgentRole::Subagent,
        })
        .await;

    let names: Vec<_> = response.specs.iter().map(|spec| spec.name.as_str()).collect();
    assert_eq!(names, ["read_file", "list_dir", "glob", "grep"]);
}
