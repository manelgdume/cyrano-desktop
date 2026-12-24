use super::*;
use crate::clients::mcp::McpClient;
use cyrano_domain::value_objects::{McpTransport, PluginCategory, PluginKind, PluginSpec};
use std::collections::HashSet;

/// The servers, with how each is reached.
fn servers() -> Vec<(CatalogEntry, McpTransport)> {
    CuratedPluginsAdapter::new()
        .execute()
        .into_iter()
        .filter_map(|entry| match entry.spec.clone() {
            PluginSpec::Mcp { transport } => Some((entry, transport)),
            _ => None,
        })
        .collect()
}

#[test]
fn there_are_valid_plugins_of_every_kind_each_with_its_own_id_and_name() {
    let entries = CuratedPluginsAdapter::new().execute();

    for entry in &entries {
        assert_eq!(entry.spec.validate(), Ok(()), "{}", entry.id);
    }
    for kind in [PluginKind::Mcp, PluginKind::Skill, PluginKind::Hook] {
        assert!(entries.iter().any(|entry| entry.spec.kind() == kind), "{kind:?}");
    }
    let ids: HashSet<_> = entries.iter().map(|entry| &entry.id).collect();
    let names: HashSet<_> = entries.iter().map(|entry| &entry.name).collect();
    assert_eq!((ids.len(), names.len()), (entries.len(), entries.len()));
}

/// Or it would be kept in the database, or go to the server without its `Bearer`.
#[test]
fn every_key_of_a_server_is_a_secret_named_as_it_is_sent() {
    for (entry, transport) in servers() {
        let names: Vec<_> = entry.inputs.iter().map(|input| input.name.clone()).collect();
        assert_eq!(transport.secret_names(), names, "{}", entry.name);
        let on_the_web = matches!(transport, McpTransport::Http { .. });
        for input in &entry.inputs {
            assert!(input.secret, "{}: {}", entry.name, input.name);
            let prefix = on_the_web.then_some("Bearer ");
            assert_eq!(input.prefix.as_deref(), prefix, "{}", entry.name);
        }
    }
}

/// Starts every server that needs no key and asks for its tools:
/// `cargo test -p cyrano-infrastructure popular_servers_live -- --ignored`.
#[tokio::test]
#[ignore = "needs the network and npx"]
async fn popular_servers_live_give_their_tools() {
    let servers = servers()
        .into_iter()
        .filter(|(entry, _)| entry.inputs.iter().all(|input| !input.required));
    let answers = servers.map(|(entry, transport)| async move {
        let tools = match McpClient::connect(&transport).await {
            Ok(client) => client.list_tools().await,
            Err(error) => Err(error),
        };
        (entry.name, tools.map(|tools| tools.len()))
    });

    for (name, tools) in futures::future::join_all(answers).await {
        println!("{name}: {tools:?}");
        assert!(tools.is_ok_and(|tools| tools > 0), "{name}");
    }
}

/// The list shows them in groups, in this order.
#[test]
fn the_servers_of_a_category_go_together() {
    let mut categories: Vec<_> = servers()
        .iter()
        .map(|(entry, _)| entry.category.unwrap())
        .collect();

    categories.dedup();

    let expected = [
        PluginCategory::Code,
        PluginCategory::Planning,
        PluginCategory::Services,
        PluginCategory::Databases,
        PluginCategory::WebSearch,
        PluginCategory::Documentation,
    ];
    assert_eq!(categories, expected);
}
