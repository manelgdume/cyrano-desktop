//! What the agents spend, kept apart from the sessions.

use super::setup::Setup;
use serde_json::{json, Value};

/// The usage of the week, as the settings show it.
fn usage(setup: &Setup) -> Value {
    setup.call("get_usage_command", json!({ "period": "week" }))
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn what_a_session_used_stays_when_it_is_rewound_and_deleted() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    let prompt_id = setup.send(&session_id, "Say hi, and nothing else.");
    setup.wait_until_idle(&session_id);

    let used = usage(&setup);

    let total = &used["total"];
    assert!(total["calls"].as_u64() >= Some(1), "{used}");
    assert_eq!(total["freeCalls"], total["calls"], "{used}");
    assert!(total["promptTokens"].as_u64() > Some(100), "{used}");
    assert_eq!(used["sessions"][0]["session"]["id"], session_id, "{used}");
    let request = json!({ "sessionId": session_id, "messageId": prompt_id });
    setup.call("rewind_session_command", request);
    assert_eq!(usage(&setup), used);
    setup.call("delete_session_command", json!({ "sessionId": session_id }));
    let deleted = usage(&setup);
    assert_eq!(deleted["total"], used["total"]);
    assert_eq!(
        deleted["sessions"],
        json!([{ "session": null, "total": used["total"] }])
    );
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn what_a_subagent_uses_goes_to_its_parent() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    let prompt = "Call the spawn_agent tool once, with access \"read\", title \"Helper\" and this task: \
                  \"Read README.md and say its title.\" Do not do the task yourself. When it is done, say ok \
                  and stop.";
    setup.send(&session_id, prompt);
    setup.wait_until_idle(&session_id);
    let subagents = setup.tool_calls(&session_id, "spawn_agent");
    assert!(!subagents.is_empty(), "{}", setup.transcript(&session_id));

    let used = usage(&setup);

    let replies = |session_id: &str| {
        let messages = setup.messages(session_id);
        let written = messages.iter().filter(|message| message["role"] == "assistant");
        written.count() as u64
    };
    let of_subagents: u64 = subagents
        .iter()
        .map(|call| replies(&Setup::text(&call["id"])))
        .sum();
    assert!(of_subagents > 0);
    assert!(
        used["total"]["calls"].as_u64() >= Some(replies(&session_id) + of_subagents),
        "{used}"
    );
    let sessions = Setup::items(&used["sessions"]);
    assert_eq!(sessions.len(), 1, "{used}");
    assert_eq!(sessions[0]["session"]["id"], session_id);
}
