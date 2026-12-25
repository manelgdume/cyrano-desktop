use super::*;
use crate::clients::test_server::TestServer;
use serde_json::json;

fn check(event: Value) -> ProviderResult<()> {
    let api = HttpApi::new("Test", "http://localhost", Auth::None).unwrap();
    api.check_event(&event)
}

#[test]
fn an_event_without_an_error_goes_on() {
    for event in [json!({"choices": []}), json!({"error": null})] {
        assert_eq!(check(event.clone()), Ok(()), "{event}");
    }
}

#[test]
fn an_event_with_an_error_fails_the_stream() {
    for (event, reason) in [
        (json!({"error": {"message": "overloaded"}}), "overloaded"),
        (json!({"error": "overloaded"}), "overloaded"),
        (json!({"error": {"code": 529}}), "stream error"),
    ] {
        let error = check(event.clone()).unwrap_err();
        assert!(
            matches!(&error, ProviderError::Temporary { reason: said, .. } if said.contains(reason)),
            "{event}: {error}"
        );
    }
}

#[tokio::test]
async fn a_request_that_waiting_may_solve_is_told_apart() {
    let busy = TestServer::start(|_| (503, r#"{"error": {"message": "overloaded"}}"#.into())).await;
    for (url, reason) in [
        (busy.url.as_str(), "overloaded"),
        ("http://127.0.0.1:1", "Test: "),
    ] {
        let api = HttpApi::new("Test", url, Auth::None).unwrap();

        let error = api.post_stream("/chat", &json!({})).await.unwrap_err();

        assert!(
            matches!(&error, ProviderError::Temporary { reason: said, .. } if said.contains(reason)),
            "{error}"
        );
    }
}
