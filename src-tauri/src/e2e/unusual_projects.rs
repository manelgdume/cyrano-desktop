//! Projects that are not a tidy repository.

use super::setup::Setup;
use serde_json::{json, Value};
use std::path::Path;

fn fill_plain_folder(root: &Path) {
    std::fs::write(root.join("notes.txt"), "notes").unwrap();
}

fn fill_repository_without_commits(root: &Path) {
    Setup::init_repository(root);
    fill_plain_folder(root);
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn in_a_folder_without_git_the_agent_works_in_the_folder() {
    let setup = Setup::in_project("plain folder", fill_plain_folder);
    let session_id = setup.start_agent();

    setup.write_with_agent(&session_id, "hello.txt", "hi");

    assert_eq!(setup.session(&session_id)["worktreePath"], Value::Null);
    assert!(setup.root.join("hello.txt").exists());
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn in_a_repository_without_commits_the_agent_works_in_the_folder() {
    let setup = Setup::in_project("no commits", fill_repository_without_commits);
    let session_id = setup.start_agent();

    setup.write_with_agent(&session_id, "hello.txt", "hi");

    assert_eq!(setup.session(&session_id)["worktreePath"], Value::Null);
    assert!(setup.root.join("hello.txt").exists());
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_folder_without_git_has_no_changes_branches_or_commits() {
    let setup = Setup::in_project("plain folder", fill_plain_folder);
    let project = json!({ "projectId": setup.project_id });
    let graph = json!({ "projectId": setup.project_id, "limit": 10 });

    let changes = setup.call("get_changes_command", project.clone());
    let branches = setup.call("list_branches_command", project);
    let graph = setup.call("get_graph_command", graph);

    assert_eq!(changes, json!({ "status": null }));
    assert_eq!(branches, json!({ "branches": [] }));
    assert_eq!(graph, json!({ "commits": [] }));
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_repository_without_commits_shows_its_files_as_changes_and_an_empty_graph() {
    let setup = Setup::in_project("no commits", fill_repository_without_commits);
    let project = json!({ "projectId": setup.project_id });
    let graph = json!({ "projectId": setup.project_id, "limit": 10 });

    let changes = setup.call("get_changes_command", project);
    let graph = setup.call("get_graph_command", graph);

    let changes = Setup::items(&changes["status"]["changes"]);
    let paths: Vec<_> = changes.iter().map(|change| &change["path"]).collect();
    assert_eq!(paths, ["notes.txt"]);
    assert_eq!(graph, json!({ "commits": [] }));
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn an_agent_has_a_worktree_in_a_folder_with_spaces_and_accents() {
    let setup = Setup::in_project("mi proyecto ñ", |root| {
        fill_repository_without_commits(root);
        Setup::git_in(root, &["add", "-A"]);
        Setup::git_in(root, &["commit", "-q", "-m", "init"]);
    });
    let session_id = setup.start_agent();

    setup.write_with_agent(&session_id, "hello.txt", "hi");

    assert!(setup.workdir(&session_id).join("notes.txt").exists());
    assert!(!setup.root.join("hello.txt").exists());
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_session_whose_worktree_was_deleted_by_hand_can_still_be_deleted() {
    let setup = Setup::new();
    let session_id = setup.start_agent_with_worktree();
    std::fs::remove_dir_all(setup.workdir(&session_id)).unwrap();

    setup.call("delete_session_command", json!({ "sessionId": session_id }));

    assert!(setup.session(&session_id).is_null());
}

/// Its calls fail, instead of falling back to the project's folder.
#[test]
#[ignore = "needs a local model (Ollama)"]
fn an_agent_whose_worktree_was_deleted_by_hand_writes_nowhere_else() {
    let setup = Setup::new();
    let session_id = setup.start_agent_with_worktree();
    std::fs::remove_dir_all(setup.workdir(&session_id)).unwrap();

    setup.send(
        &session_id,
        "Create hello.txt with the text hi, using write_file.",
    );
    setup.wait_until_idle(&session_id);

    let calls = setup.tool_calls(&session_id, "write_file");
    assert!(!calls.is_empty(), "{}", setup.transcript(&session_id));
    for call in calls {
        assert_eq!(call["status"], "error", "{call}");
    }
    assert!(!setup.root.join("hello.txt").exists());
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_folder_that_does_not_exist_is_not_added_as_a_project() {
    let setup = Setup::new();
    let missing = setup.root.with_file_name("missing");
    let request = json!({ "path": missing.to_string_lossy() });

    let error = setup.try_call("create_project_command", request).unwrap_err();

    assert_eq!(error["kind"], "invalid_input", "{error}");
    let projects = Setup::items(&setup.list("list_projects_command")["projects"]);
    assert_eq!(projects.len(), 1);
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn adding_the_same_folder_twice_gives_the_same_project() {
    let setup = Setup::new();

    let project_id = setup.create_project(&setup.root);

    assert_eq!(project_id, setup.project_id);
    let projects = Setup::items(&setup.list("list_projects_command")["projects"]);
    assert_eq!(projects.len(), 1);
}
