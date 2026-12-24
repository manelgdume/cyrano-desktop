//! The allowlist: "Always allow" on a request.

use super::setup::Setup;

const GIT_STATUS: &str = "Run the shell command `git status --short` with the bash tool, then stop.";

/// A setup where the user has always allowed `git status`.
fn setup_with_git_status_allowed() -> Setup {
    let setup = Setup::with_permission_mode("allowlist");
    let session_id = setup.start_agent();
    setup.send(&session_id, GIT_STATUS);
    let statuses = setup.wait_until_idle_answering(&session_id, "always_allow");
    assert!(
        statuses.iter().any(|status| status == "needs_permission"),
        "it did not ask\n{}",
        setup.transcript(&session_id)
    );
    setup
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn always_allowing_a_command_adds_it_to_the_allowlist() {
    let setup = setup_with_git_status_allowed();

    let rules = Setup::items(&setup.list("list_permission_rules_command")["rules"]);

    let rules: Vec<_> = rules
        .iter()
        .map(|rule| (Setup::text(&rule["tool"]), Setup::text(&rule["pattern"])))
        .collect();
    assert_eq!(rules, [("bash".into(), "git status".into())]);
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn an_always_allowed_command_runs_in_another_session_without_asking() {
    let setup = setup_with_git_status_allowed();
    let session_id = setup.start_agent();

    setup.send(&session_id, GIT_STATUS);
    setup.wait_until_idle(&session_id);

    let calls = setup.tool_calls(&session_id, "bash");
    assert!(
        calls.iter().any(|call| call["status"] == "done"),
        "{}",
        setup.transcript(&session_id)
    );
}
