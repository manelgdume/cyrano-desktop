//! The app closes in the middle of a run.

use super::setup::Setup;
use serde_json::json;

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_run_cut_short_by_closing_the_app_is_stopped_when_it_opens_again() {
    let setup = Setup::with_permission_mode("always_ask");
    let session_id = setup.start_agent();
    setup.send(
        &session_id,
        "Create notes.txt with the text todo, using write_file.",
    );
    setup.wait_until_it_asks(&session_id);

    let setup = setup.restart();

    assert_eq!(setup.status(&session_id), "stopped");
    assert_eq!(setup.last_run(&session_id)["end"]["type"], "interrupted");
    let calls = setup.tool_calls(&session_id, "write_file");
    let statuses: Vec<_> = calls.iter().map(|call| &call["status"]).collect();
    assert_eq!(statuses, ["error"]);
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_run_cut_short_by_closing_the_app_can_go_on_after_restarting() {
    let setup = Setup::with_permission_mode("always_ask");
    let session_id = setup.start_agent();
    setup.send(
        &session_id,
        "Create notes.txt with the text todo, using write_file.",
    );
    setup.wait_until_it_asks(&session_id);
    let setup = setup.restart();
    setup.set_permission_mode("never_ask");

    setup.write_with_agent(&session_id, "notes.txt", "todo");

    assert_eq!(setup.status(&session_id), "done");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn what_the_user_changed_after_a_run_cut_short_survives_rewinding_it() {
    let setup = Setup::with_permission_mode("always_ask");
    let session_id = setup.start_agent();
    let prompt_id = setup.send(
        &session_id,
        "Create notes.txt with the text todo, using write_file.",
    );
    setup.wait_until_it_asks(&session_id);
    let setup = setup.restart();
    let mine = setup.workdir(&session_id).join("mine.txt");
    std::fs::write(&mine, "mine").unwrap();

    setup.call(
        "rewind_session_command",
        json!({ "sessionId": session_id, "messageId": prompt_id }),
    );

    assert!(mine.exists());
    assert!(setup.messages(&session_id).is_empty());
}
