//! Commands that go on while the agent works.

use super::setup::Setup;

/// It says so when it starts, and would go on for two minutes.
const SERVER: &str = "echo ready; sleep 120; echo finished";

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_command_in_the_background_does_not_hold_the_agent_and_ends_with_its_turn() {
    let setup = Setup::new();
    let session_id = setup.start_agent();

    let prompt = format!(
        "Call the bash tool with the command `{SERVER}` and background set to true. \
         When it answers, stop it with stop_command, and then say done."
    );
    setup.send(&session_id, &prompt);
    setup.wait_until_idle(&session_id);

    let transcript = setup.transcript(&session_id);
    let started = setup.tool_calls(&session_id, "bash");
    let output = Setup::text(&started[0]["output"]);
    assert!(output.contains("ready"), "{transcript}");
    assert!(output.contains("[command 1 is running]"), "{transcript}");
    assert_eq!(started[0]["meta"]["background"], true, "{transcript}");
    let stopped = setup.tool_calls(&session_id, "stop_command");
    assert_eq!(stopped[0]["status"], "done", "{transcript}");
}
