use super::*;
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
            matches!(&error, ProviderError::RequestFailed(said) if said.contains(reason)),
            "{event}: {error}"
        );
    }
}
