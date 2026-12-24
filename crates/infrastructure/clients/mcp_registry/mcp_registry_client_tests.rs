use super::*;
use crate::clients::TestServer;

#[tokio::test]
async fn asks_for_the_page_that_follows_in_the_search() {
    let server = TestServer::start(|request| {
        let list = serde_json::json!({
            "servers": [],
            "metadata": { "nextCursor": request.path },
        });
        (200, list.to_string())
    })
    .await;

    let list = McpRegistryClient::new(&server.url)
        .list_servers("git hub", Some("a/b"))
        .await
        .unwrap();

    let asked = list.metadata.next_cursor.unwrap();
    assert_eq!(asked, "/?limit=30&version=latest&search=git+hub&cursor=a%2Fb");
}

#[tokio::test]
async fn a_registry_that_fails_or_makes_no_sense_is_unavailable() {
    for (status, body, reason) in [(503, "{}", "503"), (200, "[]", "unexpected answer")] {
        let server = TestServer::start(move |_| (status, body.into())).await;

        let error = McpRegistryClient::new(&server.url)
            .list_servers("github", None)
            .await
            .err()
            .unwrap();

        assert!(
            matches!(&error, PluginError::RegistryUnavailable(said) if said.contains(reason)),
            "{status}: {error}"
        );
    }
}
