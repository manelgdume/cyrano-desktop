//! A working agent: how it is stopped, and what has to wait until it is.

use super::setup::Setup;
use serde_json::{json, Value};

const LONG_TASK: &str = "Read README.md and src/prices.py one by one with read_file, then write a long and \
                         detailed essay about each of them.";

#[test]
#[ignore = "needs a local model (Ollama)"]
fn stopping_a_working_agent_ends_its_run() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    setup.send(&session_id, LONG_TASK);
    setup.wait_until("the first file to be read", || {
        !setup.tool_calls(&session_id, "read_file").is_empty()
    });

    setup.stop(&session_id);

    assert_eq!(setup.status(&session_id), "stopped");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_stopped_session_takes_a_new_prompt() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    setup.send(&session_id, LONG_TASK);
    setup.stop(&session_id);

    setup.send(&session_id, "Forget that. Just say ok. Use no tools.");
    setup.wait_until_idle(&session_id);

    assert_eq!(setup.status(&session_id), "waiting_user");
    assert!(!setup.last_reply(&session_id).is_empty());
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn stopping_an_agent_that_waits_for_permission_drops_what_it_asked() {
    let setup = Setup::with_permission_mode("always_ask");
    let session_id = setup.start_agent();
    setup.send(
        &session_id,
        "Create draft.txt with the text draft, using write_file.",
    );
    setup.wait_until_it_asks(&session_id);

    setup.stop(&session_id);

    assert_eq!(setup.status(&session_id), "stopped");
    assert_eq!(setup.history(&session_id)["pending"], json!([]));
    assert_eq!(setup.list("list_inbox_command"), json!({ "sessions": [] }));
    let calls = setup.tool_calls(&session_id, "write_file");
    let statuses: Vec<_> = calls.iter().map(|call| &call["status"]).collect();
    assert_eq!(statuses, ["denied"]);
    assert!(!setup.workdir(&session_id).join("draft.txt").exists());
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_second_prompt_waits_until_the_agent_has_ended() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    setup.send(&session_id, LONG_TASK);

    let request = json!({ "sessionId": session_id, "text": "Also say ok." });
    let error = setup.try_call("send_message_command", request).unwrap_err();

    assert_eq!(error["kind"], "conflict", "{error}");
    assert_eq!(setup.status(&session_id), "running");
    setup.stop(&session_id);
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn rewinding_a_working_agent_stops_it_first() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    let prompt_id = setup.send(&session_id, LONG_TASK);

    setup.call(
        "rewind_session_command",
        json!({ "sessionId": session_id, "messageId": prompt_id }),
    );

    assert_eq!(setup.status(&session_id), "new");
    assert!(setup.messages(&session_id).is_empty());
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn deleting_or_archiving_a_working_agent_stops_it_first() {
    let setup = Setup::new();
    for command in ["delete_session_command", "archive_session_command"] {
        let session_id = setup.start_agent();
        setup.send(&session_id, LONG_TASK);

        setup.call(command, json!({ "sessionId": session_id }));

        assert_eq!(setup.session(&session_id), Value::Null, "{command}");
    }
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn deleting_a_project_stops_its_agents_first() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    setup.send(&session_id, LONG_TASK);

    setup.call("delete_project_command", json!({ "projectId": setup.project_id }));

    assert_eq!(setup.list("list_projects_command"), json!({ "projects": [] }));
    assert_eq!(setup.list("list_sessions_command"), json!({ "sessions": [] }));
}
