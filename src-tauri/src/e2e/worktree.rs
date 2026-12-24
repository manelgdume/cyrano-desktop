//! An agent works in a worktree of its own, away from the project's folder.

use super::setup::Setup;
use serde_json::json;

#[test]
#[ignore = "needs a local model (Ollama)"]
fn an_agent_writes_in_its_worktree_and_not_in_the_project_folder() {
    let setup = Setup::new();
    let session_id = setup.start_agent();

    setup.write_with_agent(&session_id, "hello.txt", "hi");

    assert_ne!(setup.workdir(&session_id), setup.root);
    assert!(!setup.root.join("hello.txt").exists());
    assert_eq!(setup.status(&session_id), "done");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn the_changes_of_a_session_are_the_files_its_agent_wrote() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    setup.write_with_agent(&session_id, "hello.txt", "hi");

    let target = json!({ "projectId": setup.project_id, "sessionId": session_id });
    let changes = setup.call("get_changes_command", target);

    let changes = Setup::items(&changes["status"]["changes"]);
    let paths: Vec<_> = changes.iter().map(|change| &change["path"]).collect();
    assert_eq!(paths, ["hello.txt"]);
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_shell_command_runs_in_the_worktree() {
    let setup = Setup::new();
    let session_id = setup.start_agent_with_worktree();
    std::fs::write(setup.workdir(&session_id).join("draft.txt"), "draft").unwrap();

    setup.send(
        &session_id,
        "Run the shell command `git status --short` with the bash tool, then stop.",
    );
    setup.wait_until_idle(&session_id);

    let calls = setup.tool_calls(&session_id, "bash");
    let output = calls.first().map(|call| call["output"].to_string());
    assert!(
        output.is_some_and(|output| output.contains("?? draft.txt")),
        "{}",
        setup.transcript(&session_id)
    );
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn the_first_prompt_names_the_session() {
    let setup = Setup::new();
    let session_id = setup.start_agent();

    setup.send(&session_id, "Just say ok.\nUse no tools.");
    setup.wait_until_idle(&session_id);

    assert_eq!(setup.session(&session_id)["title"], "Just say ok.");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn what_the_user_picks_while_the_agent_gets_its_worktree_stays() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    setup.send(&session_id, "Just say ok. Use no tools.");

    setup.call(
        "update_session_command",
        json!({ "sessionId": session_id, "agentMode": "plan", "title": "Mine" }),
    );
    setup.wait_until_idle(&session_id);

    let session = setup.session(&session_id);
    assert_eq!(
        (&session["agentMode"], &session["title"]),
        (&json!("plan"), &json!("Mine"))
    );
    assert!(session["worktreePath"].is_string());
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_session_is_found_by_what_was_said_in_it() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    setup.start_agent_with_worktree();
    setup.send(
        &session_id,
        "Just say ok. Use no tools.\nThe code word is bramble.",
    );
    setup.wait_until_idle(&session_id);

    let found = setup.call("search_sessions_command", json!({ "query": "bramble" }));

    let found = Setup::items(&found["sessions"]);
    let ids: Vec<_> = found.iter().map(|found| &found["session"]["id"]).collect();
    assert_eq!(ids, [&session_id]);
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn deleting_a_session_removes_its_worktree() {
    let setup = Setup::new();
    let session_id = setup.start_agent_with_worktree();
    let worktree = setup.workdir(&session_id);
    std::fs::write(worktree.join("draft.txt"), "draft").unwrap();

    setup.call("delete_session_command", json!({ "sessionId": session_id }));

    assert!(!worktree.exists());
    assert!(setup.session(&session_id).is_null());
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn deleting_a_project_removes_its_worktrees_and_keeps_its_folder() {
    let setup = Setup::new();
    let session_id = setup.start_agent_with_worktree();
    let worktree = setup.workdir(&session_id);

    setup.call("delete_project_command", json!({ "projectId": setup.project_id }));

    assert!(!worktree.exists());
    assert!(setup.root.join("README.md").exists());
    assert_eq!(setup.list("list_projects_command"), json!({ "projects": [] }));
    assert_eq!(setup.list("list_sessions_command"), json!({ "sessions": [] }));
    assert_eq!(setup.git(&["branch", "--format=%(refname:short)"]), "main");
}
