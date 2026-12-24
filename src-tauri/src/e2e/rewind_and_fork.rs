//! Going back to an earlier prompt, in the same session or in a new one.

use super::setup::Setup;
use serde_json::json;

#[test]
#[ignore = "needs a local model (Ollama)"]
fn rewinding_to_a_prompt_undoes_what_came_after_it() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    setup.write_with_agent(&session_id, "one.txt", "1");
    let messages_before = setup.messages(&session_id);
    let run_before = setup.last_run(&session_id);
    let prompt_id = setup.write_with_agent(&session_id, "two.txt", "2");

    let rewound = setup.call(
        "rewind_session_command",
        json!({ "sessionId": session_id, "messageId": prompt_id }),
    );

    let worktree = setup.workdir(&session_id);
    assert!(worktree.join("one.txt").exists());
    assert!(!worktree.join("two.txt").exists());
    assert_eq!(setup.messages(&session_id), messages_before);
    assert_eq!(setup.last_run(&session_id), run_before);
    assert!(
        Setup::text(&rewound["prompt"]).contains("two.txt"),
        "{}",
        rewound["prompt"]
    );
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn rewinding_keeps_what_the_user_changed_and_tells_what_is_lost() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    let prompt_id = setup.write_with_agent(&session_id, "agent.txt", "1");
    setup.write_with_agent(&session_id, "both.txt", "2");
    let worktree = setup.workdir(&session_id);
    std::fs::write(worktree.join("both.txt"), "edited by hand").unwrap();
    std::fs::write(worktree.join("README.md"), "# Mine\n").unwrap();
    let request = json!({ "sessionId": session_id, "messageId": prompt_id });

    let files = setup.call("list_rewind_files_command", request.clone());
    setup.call("rewind_session_command", request);

    assert_eq!(
        files,
        json!({ "restored": ["agent.txt", "both.txt"], "editedByOthers": ["both.txt"] })
    );
    assert!(!worktree.join("agent.txt").exists());
    assert!(!worktree.join("both.txt").exists());
    let readme = std::fs::read_to_string(worktree.join("README.md")).unwrap();
    assert_eq!(readme, "# Mine\n");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn rewinding_to_the_first_prompt_leaves_a_new_session() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    let prompt_id = setup.write_with_agent(&session_id, "hello.txt", "hi");

    setup.call(
        "rewind_session_command",
        json!({ "sessionId": session_id, "messageId": prompt_id }),
    );

    assert!(!setup.workdir(&session_id).join("hello.txt").exists());
    assert!(setup.messages(&session_id).is_empty());
    assert_eq!(setup.status(&session_id), "new");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_fork_at_a_prompt_starts_from_the_files_and_messages_before_it() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    setup.write_with_agent(&session_id, "one.txt", "1");
    let messages_before = setup.messages(&session_id).len();
    let prompt_id = setup.write_with_agent(&session_id, "two.txt", "2");

    let forked = setup.call(
        "fork_session_command",
        json!({ "sessionId": session_id, "messageId": prompt_id }),
    );

    let fork_id = Setup::text(&forked["session"]["id"]);
    let worktree = setup.workdir(&fork_id);
    assert!(worktree.join("one.txt").exists());
    assert!(!worktree.join("two.txt").exists());
    assert_eq!(setup.messages(&fork_id).len(), messages_before);
    assert_eq!(setup.status(&fork_id), "done");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn forking_leaves_the_original_session_as_it_was() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    let prompt_id = setup.write_with_agent(&session_id, "hello.txt", "hi");
    let history_before = setup.history(&session_id);

    let forked = setup.call(
        "fork_session_command",
        json!({ "sessionId": session_id, "messageId": prompt_id }),
    );

    let fork_id = Setup::text(&forked["session"]["id"]);
    assert_ne!(setup.workdir(&fork_id), setup.workdir(&session_id));
    assert!(setup.workdir(&session_id).join("hello.txt").exists());
    assert_eq!(setup.history(&session_id), history_before);
}
