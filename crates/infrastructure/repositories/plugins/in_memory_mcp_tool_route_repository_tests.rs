use super::*;
use uuid::Uuid;

fn route(name: &str, plugin: u128) -> McpToolRoute {
    McpToolRoute {
        name: name.into(),
        plugin_id: PluginId(Uuid::from_u128(plugin)),
        tool: "search".into(),
    }
}

#[tokio::test]
async fn the_tools_of_a_plugin_are_forgotten_together() {
    let routes = InMemoryMcpToolRouteRepository::new();
    for route in [route("a", 1), route("b", 1), route("c", 2)] {
        routes.save(&route).await.unwrap();
    }
    assert_eq!(routes.get("a").await, Ok(Some(route("a", 1))));

    routes.delete_by_plugin(route("a", 1).plugin_id).await.unwrap();

    assert_eq!(routes.get("a").await, Ok(None));
    assert_eq!(routes.get("b").await, Ok(None));
    assert_eq!(routes.get("c").await, Ok(Some(route("c", 2))));
}
