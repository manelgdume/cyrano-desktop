//! The instructions a project has for its agents.

use super::setup::Setup;

#[test]
#[ignore = "needs a local model (Ollama)"]
fn the_agent_knows_what_the_project_says_in_its_files() {
    let setup = Setup::new();
    for (file, text) in [
        ("AGENTS.md", "The code name of this project is Heron.\n"),
        (
            "CLAUDE.md",
            "@AGENTS.md\nThe release day of this project is Tuesday.\n",
        ),
    ] {
        std::fs::write(setup.root.join(file), text).unwrap();
    }
    setup.git(&["add", "."]);
    setup.git(&["commit", "-q", "-m", "Add instructions"]);
    let session_id = setup.start_agent();

    let question = "Without using any tool: what are the code name and the release day of this project?";
    setup.send(&session_id, question);
    setup.wait_until_idle(&session_id);

    let reply = setup.last_reply(&session_id).to_lowercase();
    assert!(reply.contains("heron") && reply.contains("tuesday"), "{reply}");
}
