use super::*;
use cyrano_domain::entities::{
    McpCallResult, McpToolRoute, PluginId, ProjectId, Session, SessionId, ToolCallId,
};
use cyrano_domain::exceptions::{PluginError, PluginResult, StorageError};
use cyrano_domain::ports::MockCallMcpTool;
use cyrano_domain::repositories::MockMcpToolRouteRepository;
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

const PLUGIN: PluginId = PluginId(Uuid::from_u128(1));
/// The name the model has for the plugin's `search`.
const SEARCH: &str = "mcp__github__search";

/// The plugin's server ends the call of `search` like this.
fn server(answer: PluginResult<McpCallResult>) -> MockCallMcpTool {
    let mut call_mcp = MockCallMcpTool::default();
    call_mcp
        .expect_execute()
        .withf(|input| {
            input.id == PLUGIN && input.tool == "search" && input.arguments == json!({"query": "bug"})
        })
        .times(1)
        .return_const(answer);
    call_mcp
}

fn routes() -> MockMcpToolRouteRepository {
    let mut routes = MockMcpToolRouteRepository::default();
    routes
        .expect_get()
        .withf(|name| name == SEARCH)
        .times(1)
        .returning(|name| {
            Ok(Some(McpToolRoute {
                name: name.into(),
                plugin_id: PLUGIN,
                tool: "search".into(),
            }))
        });
    routes
}

async fn call(
    call_mcp: MockCallMcpTool,
    routes: MockMcpToolRouteRepository,
    name: &str,
) -> Option<ToolOutcome> {
    let service = CallPluginToolService::new(CallPluginToolServiceDeps {
        call_mcp: Arc::new(call_mcp),
        routes: Arc::new(routes),
    });
    let session = Session::new(
        SessionId(Uuid::nil()),
        ProjectId(Uuid::nil()),
        OffsetDateTime::UNIX_EPOCH,
    );
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session,
        root: "/code",
        name,
        input: &json!({"query": "bug"}),
    };
    service.execute(call).await
}

#[tokio::test]
async fn the_plugins_server_gets_the_call_under_its_own_name() {
    let call_mcp = server(Ok(McpCallResult {
        content: "3 issues".into(),
        is_error: false,
        images: vec![vec![1]],
    }));

    let outcome = call(call_mcp, routes(), SEARCH).await;

    let image = NewAttachment {
        name: "search".into(),
        data: vec![1],
    };
    let expected = ToolOutcome {
        images: vec![image],
        ..ToolOutcome::ok("3 issues", json!({"mcp_tool": "search"}))
    };
    assert_eq!(outcome, Some(expected));
}

#[tokio::test]
async fn an_error_of_the_tool_or_of_its_server_reaches_the_model() {
    let refused = McpCallResult {
        content: "no such repo".into(),
        is_error: true,
        images: vec![],
    };
    for (answer, content) in [
        (Ok(refused), "no such repo"),
        (
            Err(PluginError::server_failed("it closed")),
            "MCP call failed: it closed",
        ),
    ] {
        let outcome = call(server(answer), routes(), SEARCH).await.unwrap();

        assert_eq!((outcome.content.as_str(), outcome.is_error), (content, true));
    }
}

#[tokio::test]
async fn a_plugin_tool_without_a_route_is_not_available() {
    for route in [Ok(None), Err(StorageError::unavailable("no routes"))] {
        let mut routes = MockMcpToolRouteRepository::default();
        routes.expect_get().times(1).return_const(route.clone());

        let outcome = call(MockCallMcpTool::default(), routes, SEARCH).await;

        let reason = "The MCP tool `mcp__github__search` is not available (plugin disabled or disconnected).";
        assert_eq!(outcome, Some(ToolOutcome::error(reason)), "{route:?}");
    }
}

#[tokio::test]
async fn other_tools_are_not_its_business() {
    let outcome = call(
        MockCallMcpTool::default(),
        MockMcpToolRouteRepository::default(),
        "github_search",
    )
    .await;

    assert_eq!(outcome, None);
}
