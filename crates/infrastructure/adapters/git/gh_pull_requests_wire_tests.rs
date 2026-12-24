use super::*;
use serde_json::{json, Value};

/// What `gh pr view` says, read as the adapter does.
fn read(reply: Value) -> Option<PullRequest> {
    Lenient::<ViewedPullRequest>::read(&reply).into_pull_request()
}

#[test]
fn the_state_tells_drafts_apart_only_while_open() {
    for (state, is_draft, expected) in [
        ("OPEN", false, PullRequestState::Open),
        ("OPEN", true, PullRequestState::Draft),
        ("MERGED", false, PullRequestState::Merged),
        ("MERGED", true, PullRequestState::Merged),
        ("CLOSED", true, PullRequestState::Closed),
    ] {
        let reply = json!({
            "number": 7, "url": "https://x/pull/7", "title": "Fix", "state": state, "isDraft": is_draft,
        });
        let expected = PullRequest {
            number: 7,
            url: "https://x/pull/7".into(),
            title: "Fix".into(),
            state: expected,
        };
        assert_eq!(read(reply), Some(expected), "{state}, draft: {is_draft}");
    }
}

#[test]
fn a_reply_without_what_identifies_it_is_no_pull_request() {
    for missing in ["number", "url", "state"] {
        let mut reply = json!({"number": 7, "url": "https://x/pull/7", "title": "Fix", "state": "OPEN"});
        reply.as_object_mut().unwrap().remove(missing);
        assert_eq!(read(reply), None, "without {missing}");
    }
}

#[test]
fn an_odd_title_or_draft_flag_does_not_lose_it() {
    let reply = json!({
        "number": 7, "url": "https://x/pull/7", "title": null, "state": "OPEN", "isDraft": "no",
    });

    let found = read(reply).unwrap();

    assert_eq!(found.title, "");
    assert_eq!(found.state, PullRequestState::Open);
}
