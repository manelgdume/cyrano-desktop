//! Hooks: when they run, what for, and stopping a tool.

use super::setup::Setup;
use serde_json::{json, Value};
use std::path::PathBuf;

impl Setup {
    /// Installs a hook and gives its id.
    fn install_hook(&self, event: &str, tools: &[&str], pattern: Option<&str>, command: &str) -> String {
        let spec = json!({
            "kind": "hook",
            "event": event,
            "tools": tools,
            "pattern": pattern,
            "command": command,
        });
        let request =
            json!({ "name": event, "description": "", "spec": spec, "source": null, "secrets": [] });
        Self::text(&self.call("install_plugin_command", request)["plugin"]["id"])
    }

    /// Where the hook of [`Self::install_note`] for that event writes.
    fn note_of(&self, event: &str) -> PathBuf {
        self.data_dir.join(format!("{event}.txt"))
    }

    /// A hook that writes down what one of its variables says.
    fn install_note(&self, event: &str, variable: &str) {
        let file = self.note_of(event);
        let command = if cfg!(windows) {
            format!("Set-Content '{}' $env:{variable}", file.display())
        } else {
            format!("echo \"${variable}\" > '{}'", file.display())
        };
        self.install_hook(event, &[], None, &command);
    }

    /// What that hook wrote, waiting for it: one that does not hold the agent may end after it.
    fn read_note(&self, event: &str) -> String {
        let mut note = String::new();
        self.wait_until(&format!("the hook for {event}"), || {
            note = std::fs::read_to_string(self.note_of(event)).unwrap_or_default();
            !note.trim().is_empty()
        });
        note.trim().into()
    }
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn hooks_run_at_each_moment_of_an_agent() {
    let setup = Setup::with_permission_mode("allowlist");
    setup.install_note("run_started", "CYRANO_SESSION_ID");
    setup.install_note("permission_requested", "CYRANO_TOOL_TARGET");
    setup.install_note("post_tool_use", "CYRANO_TOOL");
    setup.install_note("run_ended", "CYRANO_RUN_END");
    let session_id = setup.start_agent();

    let prompt = "Run the shell command `git status --short` with the bash tool, then stop.";
    setup.send(&session_id, prompt);
    setup.wait_until_idle_answering(&session_id, "allow");

    assert_eq!(setup.read_note("run_started"), session_id);
    assert!(setup.read_note("permission_requested").contains("git status"));
    assert_eq!(setup.read_note("post_tool_use"), "bash");
    assert_eq!(setup.read_note("run_ended"), "replied");
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_hook_stops_only_what_it_is_for_and_only_while_it_is_on() {
    let setup = Setup::new();
    let refuse = "echo 'that file is off limits'; exit 1";
    let hook_id = setup.install_hook("pre_tool_use", &["write_file"], Some("secret"), refuse);
    let session_id = setup.start_agent();

    let write_secret = "Create a file named secret.txt containing exactly the text hello. \
                        Use the write_file tool once. If it fails, just stop: do not try another way.";
    setup.send(&session_id, write_secret);
    setup.wait_until_idle(&session_id);

    let calls = setup.tool_calls(&session_id, "write_file");
    let was_refused = |call: &Value| Setup::text(&call["output"]).contains("that file is off limits");
    assert!(calls.iter().any(was_refused), "{}", setup.transcript(&session_id));
    assert!(calls.iter().all(|call| call["status"] != "done"));

    setup.write_with_agent(&setup.start_agent(), "open.txt", "hello");
    setup.call(
        "toggle_plugin_command",
        json!({ "pluginId": hook_id, "enabled": false }),
    );
    setup.write_with_agent(&setup.start_agent(), "secret.txt", "hello");
}
