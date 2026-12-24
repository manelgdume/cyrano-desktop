//! The files of a session's worktree, as the user sees and changes them.

use super::setup::Setup;
use serde_json::{json, Value};

fn view(setup: &Setup, session_id: &str, path: &str) -> Value {
    setup.call(
        "get_file_view_command",
        json!({ "projectId": setup.project_id, "sessionId": session_id, "path": path }),
    )
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_file_the_agent_wrote_is_shown_as_new() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    setup.write_with_agent(&session_id, "hello.txt", "hi");

    let file = view(&setup, &session_id, "hello.txt");

    assert_eq!(Setup::text(&file["worktree"]).trim(), "hi");
    assert_eq!(file["head"], Value::Null);
    assert_eq!(file["index"], Value::Null);
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_file_that_does_not_exist_is_shown_without_content() {
    let setup = Setup::new();
    let session_id = setup.start_agent_with_worktree();

    let file = view(&setup, &session_id, "nowhere.txt");

    for version in ["head", "index", "worktree"] {
        assert_eq!(file[version], Value::Null, "{version}");
    }
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_file_is_saved_by_its_path_in_the_worktree_or_its_whole_path() {
    let setup = Setup::new();
    let session_id = setup.start_agent_with_worktree();
    let worktree = setup.workdir(&session_id);

    for (path, file) in [
        ("notes.txt".into(), worktree.join("notes.txt")),
        (
            worktree.join("whole.txt").to_string_lossy().into_owned(),
            worktree.join("whole.txt"),
        ),
    ] {
        let request = json!({
            "projectId": setup.project_id,
            "sessionId": session_id,
            "path": path,
            "content": "saved",
        });
        setup.call("save_file_command", request);

        assert_eq!(std::fs::read_to_string(file).unwrap(), "saved", "{path}");
    }
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_file_outside_the_worktree_is_not_saved() {
    let setup = Setup::new();
    let session_id = setup.start_agent_with_worktree();
    let beside = setup.workdir(&session_id).with_file_name("escape.txt");
    let in_project = setup.root.join("escape.txt");

    for (path, file) in [
        ("../escape.txt".into(), &beside),
        (in_project.to_string_lossy().into_owned(), &in_project),
    ] {
        let request = json!({
            "projectId": setup.project_id,
            "sessionId": session_id,
            "path": path,
            "content": "escaped",
        });
        let error = setup.try_call("save_file_command", request).unwrap_err();

        assert!(
            Setup::text(&error["message"]).contains("outside the workspace"),
            "{path}: {error}"
        );
        assert!(!file.exists(), "{path}");
    }
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn discarding_without_naming_files_discards_every_change() {
    let setup = Setup::new();
    let session_id = setup.start_agent_with_worktree();
    let worktree = setup.workdir(&session_id);
    std::fs::write(worktree.join("new.txt"), "new").unwrap();
    std::fs::write(worktree.join("README.md"), "changed").unwrap();
    let request = json!({
        "projectId": setup.project_id,
        "sessionId": session_id,
        "action": "discard",
        "paths": [],
    });

    let discarded = setup.call("change_files_command", request);

    assert_eq!(discarded["status"]["changes"], json!([]));
    assert!(!worktree.join("new.txt").exists());
    let readme = std::fs::read_to_string(worktree.join("README.md")).unwrap();
    assert_eq!(readme, "# Shop\n\nA tiny shop.\n");
}
