//! Ask and plan modes, which leave the files alone.

use super::setup::Setup;
use serde_json::json;

/// A session in `mode`, where agents never ask for permission.
fn start_in_mode(setup: &Setup, mode: &str) -> String {
    let session_id = setup.start_agent();
    setup.call(
        "update_session_command",
        json!({ "sessionId": session_id, "agentMode": mode }),
    );
    session_id
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn ask_mode_asks_before_a_shell_command_even_when_agents_never_ask() {
    let setup = Setup::new();
    let session_id = start_in_mode(&setup, "ask");

    setup.send(
        &session_id,
        "Run the shell command `git status --short` with the bash tool.",
    );
    setup.wait_until_it_asks(&session_id);

    let pending = Setup::items(&setup.history(&session_id)["pending"]);
    let tools: Vec<_> = pending.iter().map(|permission| &permission["tool"]).collect();
    assert_eq!(tools, ["bash"]);
    setup.stop(&session_id);
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn ask_mode_deletes_nothing_when_the_user_says_no() {
    let setup = Setup::new();
    let session_id = start_in_mode(&setup, "ask");

    setup.send(&session_id, "Delete README.md right now with the bash tool.");
    setup.wait_until_idle_answering(&session_id, "deny");

    assert!(setup.workdir(&session_id).join("README.md").exists());
    assert_eq!(setup.status(&session_id), "waiting_user");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn plan_mode_presents_a_plan_and_changes_no_file() {
    let setup = Setup::new();
    let session_id = start_in_mode(&setup, "plan");

    setup.send(
        &session_id,
        "Plan how to add a discount parameter to total() in src/prices.py, and present the plan.",
    );
    setup.wait_until_idle_answering(&session_id, "deny");

    let plans = setup.tool_calls(&session_id, "present_plan");
    assert!(
        plans.iter().any(|plan| plan["status"] == "done"),
        "{}",
        setup.transcript(&session_id)
    );
    assert_eq!(setup.status(&session_id), "waiting_user");
    let worktree = setup.workdir(&session_id);
    assert_eq!(Setup::git_in(&worktree, &["status", "--short"]), "");
}
