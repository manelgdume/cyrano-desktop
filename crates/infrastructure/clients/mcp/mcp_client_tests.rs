use super::*;
use crate::clients::TestServer;

fn transport(url: &str) -> McpTransport {
    McpTransport::Http {
        url: url.into(),
        headers: vec![("Authorization".into(), "Bearer abc".into())],
        secrets: vec![],
    }
}

/// A server reached at a URL, whose tools come in two pages.
async fn server() -> TestServer {
    TestServer::start(|request| {
        if !request.headers.contains("authorization: bearer abc") {
            return (401, "{}".into());
        }
        let message: Value = serde_json::from_str(&request.body).unwrap();
        let params = &message["params"];
        let result = match message["method"].as_str().unwrap() {
            "notifications/initialized" => return (202, String::new()),
            "tools/list" if params.get("cursor").is_none() => {
                json!({"tools": [{"name": "add"}, {"description": "nameless"}], "nextCursor": "2"})
            }
            "tools/list" => json!({"tools": [{"name": "subtract"}]}),
            "tools/call" => json!({"content": [{"type": "text", "text": params["name"]}], "isError": true}),
            _ => json!({}),
        };
        let response = json!({"jsonrpc": "2.0", "id": message["id"], "result": result});
        (200, response.to_string())
    })
    .await
}

#[tokio::test]
async fn lists_every_page_of_tools_and_calls_one_over_http() {
    let server = server().await;
    let client = McpClient::connect(&transport(&server.url)).await.unwrap();

    let tools = client.list_tools().await.unwrap();
    let result = client.call_tool("add", json!({})).await.unwrap();

    let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_str()).collect();
    assert_eq!(names, ["add", "subtract"]);
    let expected = McpCallResult {
        content: "add".into(),
        is_error: true,
        images: vec![],
    };
    assert_eq!(result, expected);
}

#[tokio::test]
async fn a_server_that_turns_us_down_is_not_connected() {
    let server = TestServer::start(|_| (403, "{}".into())).await;

    let error = McpClient::connect(&transport(&server.url)).await.err().unwrap();

    assert!(
        matches!(&error, PluginError::ServerFailed(reason) if reason.contains("403")),
        "{error}"
    );
}

#[tokio::test]
async fn a_program_that_is_not_there_does_not_connect() {
    let transport = McpTransport::Stdio {
        command: "cyrano-no-such-program".into(),
        args: vec![],
        env: vec![],
        secrets: vec![],
    };

    let error = McpClient::connect(&transport).await.err().unwrap();

    assert!(matches!(error, PluginError::ServerFailed(_)), "{error}");
}
