//! An agent that hands part of its work to subagents.

use super::setup::Setup;
use serde_json::{json, Value};

/// Has the agent start one subagent with this access and task.
fn delegate(access: &str, task: &str) -> String {
    format!(
        "Call the spawn_agent tool once, with access \"{access}\", title \"Helper\" and this task: \"{task}\" \
         Do not do the task yourself. When it is done, say ok and stop."
    )
}

const WRITE: &str = "Create a file named note.txt containing exactly the text hi, with the write_file tool.";

/// The only subagent the agent started.
fn subagent(setup: &Setup, session_id: &str) -> Value {
    let calls = setup.tool_calls(session_id, "spawn_agent");
    assert_eq!(calls.len(), 1, "{}", setup.transcript(session_id));
    calls[0].clone()
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_subagent_that_reads_reports_and_stays_out_of_the_session_list() {
    let setup = Setup::new();
    let session_id = setup.start_agent();

    setup.send(
        &session_id,
        &delegate("read", "Read README.md and say its title."),
    );
    setup.wait_until_idle(&session_id);

    let call = subagent(&setup, &session_id);
    let subagent_id = Setup::text(&call["id"]);
    assert_eq!(call["status"], "done", "{}", setup.transcript(&session_id));
    assert!(Setup::text(&call["output"]).contains("Shop"), "{call}");
    assert!(!setup.tool_calls(&subagent_id, "read_file").is_empty());
    assert_eq!(setup.session(&subagent_id), Value::Null);
    assert_eq!(setup.status(&session_id), "waiting_user");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn what_a_subagent_edits_is_for_review_in_its_parent_and_rewinds_with_it() {
    let setup = Setup::new();
    let session_id = setup.start_agent();

    let prompt_id = setup.send(&session_id, &delegate("edit", WRITE));
    setup.wait_until_idle(&session_id);

    let note = setup.workdir(&session_id).join("note.txt");
    assert!(note.exists(), "{}", setup.transcript(&session_id));
    assert_eq!(setup.status(&session_id), "done");
    let subagent_id = Setup::text(&subagent(&setup, &session_id)["id"]);
    assert!(!setup.messages(&subagent_id).is_empty());
    let request = json!({ "sessionId": session_id, "messageId": prompt_id });
    setup.call("rewind_session_command", request);
    assert!(!note.exists());
    assert!(setup.messages(&subagent_id).is_empty());
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn stopping_an_agent_stops_the_subagent_that_waits_for_permission() {
    let setup = Setup::with_permission_mode("always_ask");
    let session_id = setup.start_agent();
    setup.send(&session_id, &delegate("edit", WRITE));
    setup.wait_until_it_asks(&session_id);
    let pending = setup.history(&session_id)["pending"].clone();
    assert_eq!(pending[0]["subagent"], "Helper", "{pending}");

    setup.stop(&session_id);

    assert_eq!(setup.status(&session_id), "stopped");
    assert_eq!(setup.history(&session_id)["pending"], json!([]));
    let subagent_id = Setup::text(&subagent(&setup, &session_id)["id"]);
    let calls = setup.tool_calls(&subagent_id, "write_file");
    let statuses: Vec<_> = calls.iter().map(|call| &call["status"]).collect();
    assert_eq!(statuses, ["denied"]);
    assert!(!setup.workdir(&session_id).join("note.txt").exists());
}
