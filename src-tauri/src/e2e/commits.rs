//! Committing and pushing the work of a session, in a repository without a remote.

use super::setup::Setup;
use serde_json::{json, Value};

/// "Commit & push" on a session.
fn commit_and_push(setup: &Setup, session_id: &str, message: &str) -> Result<Value, Value> {
    let request = json!({
        "projectId": setup.project_id,
        "sessionId": session_id,
        "message": message,
        "all": false,
        "amend": false,
        "push": true,
    });
    setup.try_call("commit_changes_command", request)
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_commit_is_made_even_if_it_cannot_be_pushed() {
    let setup = Setup::new();
    let session_id = setup.start_agent_with_worktree();
    let worktree = setup.workdir(&session_id);
    std::fs::write(worktree.join("draft.txt"), "draft").unwrap();

    let committed = commit_and_push(&setup, &session_id, "add a draft").unwrap();

    assert_eq!(committed["commit"]["summary"], "add a draft");
    assert!(committed["pushError"].is_string(), "{committed}");
    assert_eq!(
        Setup::git_in(&worktree, &["log", "--format=%s", "-1"]),
        "add a draft"
    );
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_commit_without_changes_or_message_is_refused() {
    let setup = Setup::new();
    let session_id = setup.start_agent_with_worktree();

    for (message, reason) in [
        ("add a draft", "there is nothing to commit"),
        ("", "must not be empty"),
    ] {
        let error = commit_and_push(&setup, &session_id, message).unwrap_err();

        assert_eq!(error["kind"], "invalid_input", "{message:?}: {error}");
        assert!(
            Setup::text(&error["message"]).contains(reason),
            "{message:?}: {error}"
        );
    }
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_branch_cannot_be_synced_without_a_remote() {
    let setup = Setup::new();
    let session_id = setup.start_agent_with_worktree();
    let request = json!({
        "projectId": setup.project_id,
        "sessionId": session_id,
        "action": { "type": "sync" },
    });

    let error = setup.try_call("sync_branch_command", request).unwrap_err();

    assert_eq!(error["kind"], "port", "{error}");
}
