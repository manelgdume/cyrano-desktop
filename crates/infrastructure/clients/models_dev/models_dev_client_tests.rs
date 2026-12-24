use super::*;
use crate::clients::TestServer;

#[tokio::test]
async fn nothing_about_the_user_goes_in_the_request() {
    let (asked, request) = std::sync::mpsc::channel();
    let server = TestServer::start(move |request| {
        asked.send(request).unwrap();
        (200, r#"{"openai": {"models": {}}, "odd": 3}"#.into())
    })
    .await;

    let providers = ModelsDevClient::new(&server.url).list_providers().await.unwrap();

    assert_eq!(providers.keys().collect::<Vec<_>>(), ["odd", "openai"]);
    let request = request.recv().unwrap();
    let headers: Vec<&str> = request
        .headers
        .lines()
        .filter_map(|line| line.split(':').next())
        .filter(|name| !name.is_empty())
        .collect();
    assert_eq!(headers, ["accept", "user-agent", "accept-encoding", "host"]);
    assert_eq!((request.path.as_str(), request.body.as_str()), ("/", ""));
}

#[tokio::test]
async fn a_list_that_fails_or_makes_no_sense_is_an_error() {
    for (status, body, reason) in [(503, "{}", "503"), (200, "[]", "unexpected answer")] {
        let server = TestServer::start(move |_| (status, body.into())).await;

        let error = ModelsDevClient::new(&server.url)
            .list_providers()
            .await
            .err()
            .unwrap();

        assert!(
            matches!(&error, ProviderError::RequestFailed(said) if said.contains(reason)),
            "{status}: {error}"
        );
    }
}
