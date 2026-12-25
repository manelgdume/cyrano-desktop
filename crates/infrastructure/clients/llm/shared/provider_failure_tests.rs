use super::*;

fn failure(status: u16, reason: &str) -> ProviderError {
    let status = StatusCode::from_u16(status).unwrap();
    ProviderFailure::of_status(status, &HeaderMap::new(), reason.into())
}

#[test]
fn only_what_waiting_may_solve_is_temporary() {
    for (status, reason, temporary) in [
        (429, "Rate limit reached", true),
        (
            429,
            "You exceeded your quota, check your plan and billing details",
            false,
        ),
        (
            429,
            "You exceeded your quota, check your billing details. Please retry in 12s.",
            true,
        ),
        (408, "timeout", true),
        (500, "internal error", true),
        (529, "Overloaded", true),
        (501, "not implemented", false),
        (400, "invalid schema", false),
        (401, "invalid key", false),
        (402, "no credit", false),
    ] {
        let failure = failure(status, reason);

        let found = matches!(failure, ProviderError::Temporary { .. });
        assert_eq!(found, temporary, "{status}, {reason}");
    }
}

#[test]
fn a_conversation_that_does_not_fit_is_told_apart() {
    for reason in [
        "This model's maximum context length is 128000 tokens",
        "prompt is too long: 210000 tokens > 200000 maximum",
        "The input token count (1200000) exceeds the maximum number of tokens allowed (1048576)",
        "the request exceeds the available context size, try increasing it",
    ] {
        let expected = ProviderError::ContextExceeded(reason.into());

        assert_eq!(failure(400, reason), expected);
        assert_eq!(ProviderFailure::of_broken_reply(reason.into()), expected);
    }
}

#[test]
fn it_waits_as_long_as_the_provider_asks() {
    for (header, expected) in [("7", Some(Duration::from_secs(7))), ("soon", None)] {
        let headers = HeaderMap::from_iter([(RETRY_AFTER, header.parse().unwrap())]);

        let failure = ProviderFailure::of_status(StatusCode::TOO_MANY_REQUESTS, &headers, "slow".into());

        assert!(
            matches!(failure, ProviderError::Temporary { retry_after, .. } if retry_after == expected),
            "{header}"
        );
    }
}
