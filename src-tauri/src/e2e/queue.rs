//! More agents than may work at once.

use super::setup::Setup;
use serde_json::json;

#[test]
#[ignore = "needs a local model (Ollama)"]
fn with_one_slot_a_second_agent_queues_and_then_runs() {
    let setup = Setup::new();
    setup.update_settings(json!({ "maxParallelAgents": 1 }));
    let (first, second) = (setup.start_agent(), setup.start_agent());

    setup.send(&first, "Read README.md and summarize it.");
    setup.send(&second, "Read src/prices.py and explain it.");
    let status_while_first_works = setup.status(&second);
    setup.wait_until_idle(&first);
    setup.wait_until_idle(&second);

    assert_eq!(status_while_first_works, "queued");
    assert_eq!(setup.status(&second), "waiting_user");
    assert!(!setup.last_reply(&second).is_empty());
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_queued_agent_that_is_stopped_never_runs() {
    let setup = Setup::new();
    setup.update_settings(json!({ "maxParallelAgents": 1 }));
    let (first, second) = (setup.start_agent(), setup.start_agent());
    setup.send(&first, "Read README.md and summarize it.");
    setup.send(&second, "Read src/prices.py and explain it.");

    setup.stop(&second);
    setup.wait_until_idle(&first);

    assert_eq!(setup.status(&second), "stopped");
    assert_eq!(setup.last_reply(&second), "");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn agents_that_work_at_once_have_a_worktree_each() {
    let setup = Setup::new();
    let (first, second) = (setup.start_agent(), setup.start_agent());

    setup.send(&first, "Just say ok. Use no tools.");
    setup.send(&second, "Just say ok. Use no tools.");
    setup.wait_until_idle(&first);
    setup.wait_until_idle(&second);

    assert_ne!(setup.workdir(&first), setup.workdir(&second));
    assert_ne!(setup.workdir(&first), setup.root);
    assert_ne!(setup.workdir(&second), setup.root);
}
