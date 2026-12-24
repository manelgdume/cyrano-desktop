use super::*;
use crate::response::ListToolSpecsServiceResponse;
use crate::services::MockListToolSpecsService;
use cyrano_domain::entities::ToolSpec;
use cyrano_domain::value_objects::AgentMode;
use serde_json::json;

fn tool() -> ToolSpec {
    ToolSpec {
        name: "mcp__github__list_issues".into(),
        description: "List issues".into(),
        input_schema: json!({"type": "object"}),
    }
}

#[tokio::test]
async fn it_has_the_prompt_the_variables_and_the_tools_of_the_mode() {
    for agent_mode in AgentMode::ALL {
        let mut tool_specs = MockListToolSpecsService::default();
        tool_specs
            .expect_execute()
            .withf(move |request| request.agent_mode == agent_mode)
            .times(1)
            .returning(|_| ListToolSpecsServiceResponse { specs: vec![tool()] });
        let use_case = DescribeAgentModeUseCase::new(DescribeAgentModeUseCaseDeps {
            tool_specs: Arc::new(tool_specs),
        });

        let response = use_case
            .execute(DescribeAgentModeUseCaseRequest { agent_mode })
            .await
            .unwrap();

        assert_eq!(
            response.default_prompt,
            agent_mode.default_prompt(),
            "{agent_mode:?}"
        );
        assert_eq!(response.variables, PromptVariable::ALL, "{agent_mode:?}");
        assert_eq!(response.tools, [tool()], "{agent_mode:?}");
    }
}
