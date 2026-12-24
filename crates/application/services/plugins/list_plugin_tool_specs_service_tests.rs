use super::*;
use crate::response::{ConnectPluginServerServiceResponse, ListActivePluginsServiceResponse};
use crate::services::{MockConnectPluginServerService, MockListActivePluginsService};
use cyrano_domain::entities::{PluginId, ServerState};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::repositories::MockMcpToolRouteRepository;
use cyrano_domain::value_objects::{McpTransport, PluginSpec};
use mockall::predicate::eq;
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

fn plugin(spec: PluginSpec) -> Plugin {
    let id = PluginId(Uuid::from_u128(0xabcd));
    Plugin::new(id, "GitHub", "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap()
}

fn github() -> Plugin {
    let transport = McpTransport::Stdio {
        command: "gh-mcp".into(),
        args: vec![],
        env: vec![],
        secrets: vec![],
    };
    plugin(PluginSpec::Mcp { transport })
}

fn tool(name: &str, description: &str) -> ToolSpec {
    ToolSpec {
        name: name.into(),
        description: description.into(),
        input_schema: json!({"type": "object"}),
    }
}

/// These plugins are on.
fn active(plugins: Vec<Plugin>) -> MockListActivePluginsService {
    let mut active = MockListActivePluginsService::default();
    active
        .expect_execute()
        .times(1)
        .return_once(|| Ok(ListActivePluginsServiceResponse { plugins }));
    active
}

/// The server of `github()` has this tool.
fn server(tool: ToolSpec) -> MockConnectPluginServerService {
    let state = ServerState {
        connected: true,
        tools: vec![tool],
        error: None,
    };
    let mut connect = MockConnectPluginServerService::default();
    connect
        .expect_execute()
        .withf(|request| *request.plugin == github())
        .times(1)
        .return_once(|_| ConnectPluginServerServiceResponse { state });
    connect
}

/// This name leads to that tool of the server.
fn route(name: &str, tool: &str) -> MockMcpToolRouteRepository {
    let route = McpToolRoute {
        name: name.into(),
        plugin_id: github().id,
        tool: tool.into(),
    };
    let mut routes = MockMcpToolRouteRepository::default();
    routes
        .expect_save()
        .with(eq(route))
        .times(1)
        .returning(|_| Ok(()));
    routes
}

async fn list(
    active: MockListActivePluginsService,
    connect: MockConnectPluginServerService,
    routes: MockMcpToolRouteRepository,
) -> Vec<ToolSpec> {
    let service = ListPluginToolSpecsService::new(ListPluginToolSpecsServiceDeps {
        active: Arc::new(active),
        connect: Arc::new(connect),
        routes: Arc::new(routes),
    });
    service.execute().await
}

#[tokio::test]
async fn a_servers_tools_are_named_after_its_plugin_and_lead_to_it() {
    let name = "mcp__githubabcd__echo";

    let tools = list(
        active(vec![github()]),
        server(tool("echo", "Echoes")),
        route(name, "echo"),
    )
    .await;

    assert_eq!(tools, [tool(name, "[GitHub] Echoes")]);
}

/// Providers take letters, digits, `_` and `-`, up to 64.
#[tokio::test]
async fn a_name_that_providers_do_not_take_is_adapted_but_leads_to_the_same_tool() {
    let long = "a".repeat(80);
    let cut = format!("mcp__githubabcd__{}", "a".repeat(47));
    for (own, name) in [
        ("issues.list-all_año", "mcp__githubabcd__issues_list-all_a_o"),
        (long.as_str(), cut.as_str()),
    ] {
        let tools = list(active(vec![github()]), server(tool(own, "")), route(name, own)).await;

        assert_eq!(tools[0].name, name);
    }
}

#[tokio::test]
async fn plugins_without_a_server_offer_no_tools() {
    let skill = plugin(PluginSpec::always_skill("Be brief."));

    let tools = list(
        active(vec![skill]),
        MockConnectPluginServerService::default(),
        MockMcpToolRouteRepository::default(),
    )
    .await;

    assert_eq!(tools, []);
}

/// The agent works without them.
#[tokio::test]
async fn plugins_that_can_not_be_read_offer_no_tools() {
    let mut active = MockListActivePluginsService::default();
    active
        .expect_execute()
        .times(1)
        .returning(|| Err(StorageError::unavailable("disk full").into()));

    let tools = list(
        active,
        MockConnectPluginServerService::default(),
        MockMcpToolRouteRepository::default(),
    )
    .await;

    assert_eq!(tools, []);
}
