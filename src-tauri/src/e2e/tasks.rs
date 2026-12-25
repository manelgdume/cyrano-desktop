//! The list of tasks the agent shows.

use super::setup::Setup;
use serde_json::json;

#[test]
#[ignore = "needs a local model (Ollama)"]
fn the_tasks_the_agent_tells_reach_the_ui() {
    let setup = Setup::new();
    let session_id = setup.start_agent();

    let prompt = "Call the update_tasks tool once, with two tasks: `Read` with status done and \
                  `Write` with status pending. Then stop.";
    setup.send(&session_id, prompt);
    setup.wait_until_idle(&session_id);

    let calls = setup.tool_calls(&session_id, "update_tasks");
    let expected = json!([
        {"content": "Read", "status": "done"},
        {"content": "Write", "status": "pending"},
    ]);
    assert!(
        calls.iter().any(|call| call["meta"]["tasks"] == expected),
        "{}",
        setup.transcript(&session_id)
    );
}
