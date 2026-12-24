use super::*;
use crate::clients::TestServer;

fn adapter(url: &str) -> McpRegistryAdapter {
    McpRegistryAdapter::new(McpRegistryAdapterDeps {
        registry: Arc::new(McpRegistryClient::new(url)),
    })
}

#[tokio::test]
async fn it_gives_the_servers_found_and_where_the_next_page_starts() {
    for (cursor, next_cursor) in [("2", Some("2")), ("", None)] {
        let server = TestServer::start(move |_| {
            let list = serde_json::json!({
                "servers": [{ "server": {
                    "name": "a/commit-notes", "description": "d",
                    "remotes": [{ "type": "streamable-http", "url": "https://example.com/mcp" }]
                }}],
                "metadata": { "nextCursor": cursor },
            });
            (200, list.to_string())
        })
        .await;
        let input = SearchPluginRegistryInput {
            search: "commit",
            cursor: None,
        };

        let page = adapter(&server.url).execute(input).await.unwrap();

        let ids: Vec<&str> = page.entries.iter().map(|entry| entry.id.as_str()).collect();
        assert_eq!(ids, ["a/commit-notes"]);
        assert_eq!(page.next_cursor.as_deref(), next_cursor, "{cursor:?}");
    }
}

/// Hits the real registry: `cargo test -p cyrano-infrastructure registry_live -- --ignored`.
#[tokio::test]
#[ignore = "needs the network"]
async fn registry_live_pages_of_a_search() {
    let registry = adapter(McpRegistryClient::URL);

    let first = registry
        .execute(SearchPluginRegistryInput {
            search: "github",
            cursor: None,
        })
        .await
        .unwrap();
    let second = registry
        .execute(SearchPluginRegistryInput {
            search: "github",
            cursor: first.next_cursor.as_deref(),
        })
        .await
        .unwrap();

    assert!(!first.entries.is_empty(), "nothing the app can install");
    assert!(first.next_cursor.is_some(), "no second page");
    assert!(first.entries.iter().all(|entry| entry.spec.validate().is_ok()));
    assert_ne!(first.entries, second.entries);
}
