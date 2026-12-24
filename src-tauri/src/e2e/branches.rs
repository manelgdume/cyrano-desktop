//! A session that starts from another branch.

use super::setup::Setup;
use serde_json::{json, Value};

/// A project on `main` with another branch, `feature`, that has one more file.
fn setup_with_feature_branch() -> Setup {
    let setup = Setup::new();
    setup.git(&["checkout", "-q", "-b", "feature"]);
    std::fs::write(setup.root.join("FEATURE.md"), "feature\n").unwrap();
    setup.git(&["add", "-A"]);
    setup.git(&["commit", "-q", "-m", "feature"]);
    setup.git(&["checkout", "-q", "main"]);
    setup
}

/// A session from `feature` with its agent's file committed. Gives its id and its branch.
fn commit_from_feature(setup: &Setup) -> (String, String) {
    let session_id =
        setup.start_agent_with(json!({ "projectId": setup.project_id, "baseBranch": "feature" }));
    setup.write_with_agent(&session_id, "discount.txt", "10");
    let commit = json!({
        "projectId": setup.project_id,
        "sessionId": session_id,
        "message": "add the discount",
        "all": false,
        "amend": false,
        "push": false,
    });
    setup.call("commit_changes_command", commit);
    let branch = Setup::text(&setup.session(&session_id)["branch"]);
    (session_id, branch)
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn the_branches_of_a_project_are_listed_with_the_current_one_first() {
    let setup = setup_with_feature_branch();

    let listed = setup.call("list_branches_command", json!({ "projectId": setup.project_id }));

    let branches: Vec<(String, Value)> = Setup::items(&listed["branches"])
        .iter()
        .map(|branch| (Setup::text(&branch["name"]), branch["current"].clone()))
        .collect();
    assert_eq!(
        branches,
        [("main".into(), json!(true)), ("feature".into(), json!(false))]
    );
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_session_from_another_branch_commits_on_top_of_it() {
    let setup = setup_with_feature_branch();

    let (session_id, branch) = commit_from_feature(&setup);

    let log = setup.git(&["log", "--format=%s", &branch]);
    assert_eq!(log, "add the discount\nfeature\ninit");
    assert_eq!(setup.git(&["log", "--format=%s", "main"]), "init");
    let graph = setup.call(
        "get_graph_command",
        json!({ "projectId": setup.project_id, "sessionId": session_id, "limit": 50 }),
    );
    assert_eq!(graph["commits"][0]["summary"], "add the discount");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn deleting_a_session_keeps_the_branch_with_its_commits() {
    let setup = setup_with_feature_branch();
    let (session_id, branch) = commit_from_feature(&setup);

    setup.call("delete_session_command", json!({ "sessionId": session_id }));

    let log = setup.git(&["log", "--format=%s", "-1", &branch]);
    assert_eq!(log, "add the discount");
}
