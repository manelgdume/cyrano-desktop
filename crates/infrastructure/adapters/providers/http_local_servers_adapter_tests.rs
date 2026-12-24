use super::*;
use crate::clients::TestServer;

async fn probe(base_url: &str) -> ServerProbe {
    let input = ProbeLocalServerInput {
        id: "lmstudio",
        base_url,
    };
    HttpLocalServersAdapter::new().execute(input).await
}

#[tokio::test]
async fn a_server_that_answers_says_which_models_it_has() {
    let server = TestServer::start(|_| (200, r#"{"data":[{"id":"qwen3"},{"id":"gemma4"}]}"#.into())).await;

    let probe = probe(&server.url).await;

    let expected = ServerProbe {
        id: "lmstudio".into(),
        base_url: server.url.clone(),
        reachable: true,
        models: vec!["gemma4".into(), "qwen3".into()],
        error: None,
    };
    assert_eq!(probe, expected);
}

#[tokio::test]
async fn a_server_that_fails_is_not_reachable_and_says_why() {
    let server = TestServer::start(|_| (500, r#"{"error":{"message":"starting"}}"#.into())).await;

    let probe = probe(&server.url).await;

    assert!(!probe.reachable);
    assert!(probe.models.is_empty());
    assert!(
        probe
            .error
            .as_deref()
            .is_some_and(|error| error.contains("starting")),
        "{probe:?}"
    );
}
