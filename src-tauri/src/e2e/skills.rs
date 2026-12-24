//! Skills: bringing them from a folder, and the agent reading them when they are for its task.

use super::setup::Setup;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

impl Setup {
    /// A folder with a skill that says the word for each release, one of them in another file.
    fn write_release_skill(&self) -> PathBuf {
        let folder = self.data_dir.join("my-skills");
        let skill = folder.join("release-words");
        std::fs::create_dir_all(&skill).unwrap();
        let text = "---\nname: release-words\n\
                    description: Use it whenever you are asked for the word of a release.\n---\n\n\
                    The word of the spring release is `marmot`.\n\
                    The word of the autumn release is in the file `autumn.md` of this skill.\n";
        std::fs::write(skill.join("SKILL.md"), text).unwrap();
        std::fs::write(skill.join("autumn.md"), "The word is `ocelot`.\n").unwrap();
        folder
    }

    /// Brings every skill found in that folder, and gives the plugins there are then.
    fn import_skills(&self, folder: &Path) -> Vec<Value> {
        let found = self.call("find_skills_command", json!({ "source": folder }));
        let paths: Vec<Value> = Setup::items(&found["skills"])
            .iter()
            .map(|skill| skill["path"].clone())
            .collect();
        self.call(
            "install_skills_command",
            json!({ "source": folder, "paths": paths }),
        );
        Setup::items(&self.list("list_plugins_command")["plugins"])
    }

    /// The agent's answer to that question, in a session of its own.
    fn ask(&self, question: &str) -> (String, String) {
        let session_id = self.start_agent();
        self.send(&session_id, question);
        self.wait_until_idle(&session_id);
        let reply = self.last_reply(&session_id).to_lowercase();
        (session_id, reply)
    }
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn an_agent_reads_an_imported_skill_and_its_files_when_they_are_for_its_task() {
    let setup = Setup::new();
    let plugins = setup.import_skills(&setup.write_release_skill());
    assert_eq!(plugins.len(), 1);
    assert_eq!(plugins[0]["spec"]["files"], json!(["autumn.md"]));

    let (session_id, reply) = setup.ask("What is the word of the autumn release? Look in your skills.");

    let calls = setup.tool_calls(&session_id, "use_skill");
    let transcript = setup.transcript(&session_id);
    assert!(calls.iter().any(|call| call["status"] == "done"), "{transcript}");
    assert!(reply.contains("ocelot"), "{transcript}");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_skill_changed_to_be_in_every_prompt_needs_no_reading() {
    let setup = Setup::new();
    let plugins = setup.import_skills(&setup.write_release_skill());
    let change = json!({
        "pluginId": plugins[0]["id"],
        "name": "release-words",
        "description": "",
        "content": "The word of the spring release is `capybara`.",
        "applies": "always",
    });
    setup.call("update_skill_command", change);

    let (session_id, reply) = setup.ask("What is the word of the spring release? Answer with only the word.");

    let transcript = setup.transcript(&session_id);
    assert!(reply.contains("capybara"), "{transcript}");
    assert!(
        setup.tool_calls(&session_id, "use_skill").is_empty(),
        "{transcript}"
    );
}
