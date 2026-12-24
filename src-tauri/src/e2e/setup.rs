//! What every end-to-end test starts from: the real backend and a project of its own.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{get_ipc_response, mock_builder, mock_context, noop_assets, MockRuntime, INVOKE_KEY};
use tauri::webview::InvokeRequest;
use tauri::{App, WebviewWindow, WebviewWindowBuilder};
use tempfile::TempDir;

/// The longest a turn of a local model may take.
const TURN_LIMIT: Duration = Duration::from_secs(600);
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// The backend as the UI sees it: commands in, JSON out.
struct Backend {
    webview: WebviewWindow<MockRuntime>,
    _app: App<MockRuntime>,
}

impl Backend {
    fn start(data_dir: &Path) -> Self {
        std::env::set_var("CYRANO_SECRETS", "memory");
        let builder = cyrano_infrastructure::ipc::specta_builder::<MockRuntime>();
        let app = mock_builder()
            .invoke_handler(builder.invoke_handler())
            .build(mock_context(noop_assets()))
            .expect("mock app");
        builder.mount_events(&app).expect("events");
        tauri::async_runtime::block_on(crate::wiring::register_use_cases(app.handle(), data_dir))
            .expect("wiring");
        let webview = WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .expect("webview");
        Self { webview, _app: app }
    }

    /// Calls a command the way the UI does (`{ request }`).
    fn invoke(&self, command: &str, body: Value) -> Result<Value, Value> {
        let request = InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: "http://tauri.localhost".parse().unwrap(),
            body: InvokeBody::Json(body),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.to_string(),
        };
        get_ipc_response(&self.webview, request)
            .map(|response| response.deserialize::<Value>().unwrap_or(Value::Null))
    }
}

/// A running backend with one project, where agents never ask for permission.
pub(super) struct Setup {
    backend: Backend,
    /// The project's folder.
    pub root: PathBuf,
    pub project_id: String,
    pub data_dir: PathBuf,
    /// Dropped last, once the backend has let go of its files.
    _folder: TempDir,
}

impl Setup {
    /// The project is a repository with one commit on `main`.
    pub fn new() -> Self {
        Self::in_project("shop", |root| {
            std::fs::create_dir_all(root.join("src")).unwrap();
            std::fs::write(root.join("README.md"), "# Shop\n\nA tiny shop.\n").unwrap();
            let prices = "def total(items):\n    return sum(i['price'] for i in items)\n";
            std::fs::write(root.join("src/prices.py"), prices).unwrap();
            Self::init_repository(root);
            Self::git_in(root, &["add", "-A"]);
            Self::git_in(root, &["commit", "-q", "-m", "init"]);
        })
    }

    pub fn with_permission_mode(mode: &str) -> Self {
        let setup = Self::new();
        setup.set_permission_mode(mode);
        setup
    }

    /// The project is a folder called `name`, with what `fill` puts in it.
    pub fn in_project(name: &str, fill: impl FnOnce(&Path)) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let data_dir = folder.path().join("data");
        let root = folder.path().join(name);
        std::fs::create_dir_all(&data_dir).unwrap();
        std::fs::create_dir_all(&root).unwrap();
        fill(&root);
        let mut setup = Self {
            backend: Backend::start(&data_dir),
            root,
            project_id: String::new(),
            data_dir,
            _folder: folder,
        };
        setup.project_id = setup.create_project(&setup.root);
        setup.update_settings(json!({
            "defaultModel": { "type": "set", "value": Self::model() },
            "worktreePerAgent": true,
            "permissionMode": "never_ask",
        }));
        setup
    }

    pub fn init_repository(root: &Path) {
        Self::git_in(root, &["init", "-q", "-b", "main"]);
        for (key, value) in [
            ("user.name", "Test"),
            ("user.email", "test@example.com"),
            ("commit.gpgsign", "false"),
            ("core.autocrlf", "false"),
        ] {
            Self::git_in(root, &["config", key, value]);
        }
    }

    pub fn model() -> String {
        std::env::var("CYRANO_E2E_MODEL").unwrap_or_else(|_| "ollama/gemma4:e4b".into())
    }

    /// The small default model names the wrong colours, also when Ollama is asked directly.
    pub fn picture_model() -> String {
        std::env::var("CYRANO_E2E_PICTURE_MODEL").unwrap_or_else(|_| "ollama/gemma4:26b".into())
    }

    /// Closes the app, whatever it is doing, and opens it again on the same data.
    pub fn restart(self) -> Self {
        let Self {
            backend,
            root,
            project_id,
            data_dir,
            _folder,
        } = self;
        drop(backend);
        Self {
            backend: Backend::start(&data_dir),
            root,
            project_id,
            data_dir,
            _folder,
        }
    }

    // ---- commands

    pub fn try_call(&self, command: &str, request: Value) -> Result<Value, Value> {
        self.backend.invoke(command, json!({ "request": request }))
    }

    pub fn call(&self, command: &str, request: Value) -> Value {
        self.try_call(command, request.clone())
            .unwrap_or_else(|error| panic!("{command} {request} failed: {error}"))
    }

    /// A command that takes no request.
    pub fn list(&self, command: &str) -> Value {
        self.backend
            .invoke(command, json!({}))
            .unwrap_or_else(|error| panic!("{command} failed: {error}"))
    }

    pub fn create_project(&self, folder: &Path) -> String {
        let request = json!({ "path": folder.to_string_lossy() });
        Self::text(&self.call("create_project_command", request)["project"]["id"])
    }

    pub fn update_settings(&self, patch: Value) {
        self.call("update_settings_command", json!({ "patch": patch }));
    }

    pub fn set_permission_mode(&self, mode: &str) {
        self.update_settings(json!({ "permissionMode": mode }));
    }

    /// Runs git in the project's folder and gives what it printed.
    pub fn git(&self, arguments: &[&str]) -> String {
        Self::git_in(&self.root, arguments)
    }

    pub fn git_in(folder: &Path, arguments: &[&str]) -> String {
        let output = Command::new("git")
            .args(arguments)
            .current_dir(folder)
            .output()
            .unwrap();
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "git {arguments:?}: {errors}");
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    // ---- agents

    /// A new agent session, with no prompt yet.
    pub fn start_agent(&self) -> String {
        self.start_agent_with(json!({ "projectId": self.project_id }))
    }

    pub fn start_agent_with(&self, request: Value) -> String {
        Self::text(&self.call("start_agent_session_command", request)["session"]["id"])
    }

    /// A session whose agent has answered one prompt, so it has its worktree.
    pub fn start_agent_with_worktree(&self) -> String {
        let session_id = self.start_agent();
        self.send(&session_id, "Just say ok. Use no tools.");
        self.wait_until_idle(&session_id);
        session_id
    }

    /// Sends a prompt and gives its message id.
    pub fn send(&self, session_id: &str, text: &str) -> String {
        let request = json!({ "sessionId": session_id, "text": text });
        Self::text(&self.call("send_message_command", request)["message"]["id"])
    }

    /// Has the agent write a file and waits until it is there. Gives the prompt's message id.
    pub fn write_with_agent(&self, session_id: &str, file: &str, content: &str) -> String {
        let prompt = format!(
            "Create a file named {file} containing exactly the text {content}. \
             Use the write_file tool. Then stop."
        );
        let prompt_id = self.send(session_id, &prompt);
        self.wait_until_idle(session_id);
        assert!(
            self.workdir(session_id).join(file).exists(),
            "the agent did not write {file}\n{}",
            self.transcript(session_id)
        );
        prompt_id
    }

    pub fn session(&self, session_id: &str) -> Value {
        self.overview(session_id)["session"].clone()
    }

    /// What its agent did last, or is doing; null before the first prompt.
    pub fn last_run(&self, session_id: &str) -> Value {
        self.overview(session_id)["lastRun"].clone()
    }

    fn overview(&self, session_id: &str) -> Value {
        Self::items(&self.list("list_sessions_command")["sessions"])
            .into_iter()
            .find(|overview| overview["session"]["id"] == session_id)
            .unwrap_or(Value::Null)
    }

    /// What the UI shows of the session.
    pub fn status(&self, session_id: &str) -> String {
        match self.last_run(session_id) {
            Value::Null => "new".into(),
            run => Self::text(&run["status"]),
        }
    }

    /// Where the session's agent works: its worktree, or the project's folder without one.
    pub fn workdir(&self, session_id: &str) -> PathBuf {
        self.session(session_id)["worktreePath"]
            .as_str()
            .map_or_else(|| self.root.clone(), PathBuf::from)
    }

    pub fn history(&self, session_id: &str) -> Value {
        self.call("get_session_history_command", json!({ "sessionId": session_id }))
    }

    pub fn messages(&self, session_id: &str) -> Vec<Value> {
        Self::items(&self.history(session_id)["messages"])
    }

    /// The calls the agent made to one tool.
    pub fn tool_calls(&self, session_id: &str, tool: &str) -> Vec<Value> {
        let mut calls = Self::items(&self.history(session_id)["toolCalls"]);
        calls.retain(|call| call["name"] == tool);
        calls
    }

    /// What the agent said last, without its thinking.
    pub fn last_reply(&self, session_id: &str) -> String {
        let messages = self.messages(session_id);
        let reply = messages.iter().rfind(|message| message["role"] == "assistant");
        reply.map_or_else(String::new, |message| {
            Self::items(&message["blocks"])
                .iter()
                .filter(|block| block["type"] == "text")
                .filter_map(|block| block["text"].as_str())
                .collect()
        })
    }

    /// What happened in a session, to explain a failure.
    pub fn transcript(&self, session_id: &str) -> String {
        let history = self.history(session_id);
        let mut lines = vec![format!("session: {}", self.overview(session_id))];
        for message in Self::items(&history["messages"]) {
            lines.push(format!("{}: {}", message["role"], message["blocks"]));
        }
        for call in Self::items(&history["toolCalls"]) {
            lines.push(format!("{} {}: {}", call["name"], call["status"], call["output"]));
        }
        lines.join("\n")
    }

    // ---- waiting

    /// Waits for the agent to end its turn, in a test where it should not ask for permission.
    /// Gives the statuses it went through.
    pub fn wait_until_idle(&self, session_id: &str) -> Vec<String> {
        let statuses = self.wait_until_idle_answering(session_id, "deny");
        assert!(
            !statuses.iter().any(|status| status == "needs_permission"),
            "it asked for permission\n{}",
            self.transcript(session_id)
        );
        statuses
    }

    /// Like [`Self::wait_until_idle`], giving `decision` to each permission it asks for.
    pub fn wait_until_idle_answering(&self, session_id: &str, decision: &str) -> Vec<String> {
        let mut statuses: Vec<String> = Vec::new();
        self.wait_until("the agent to end its turn", || {
            let status = self.status(session_id);
            if statuses.last() != Some(&status) {
                statuses.push(status.clone());
            }
            match status.as_str() {
                "running" | "queued" => false,
                "needs_permission" => {
                    self.answer_permissions(session_id, decision);
                    false
                }
                _ => true,
            }
        });
        statuses
    }

    /// Waits for the agent to ask for permission, and leaves it waiting.
    pub fn wait_until_it_asks(&self, session_id: &str) {
        self.wait_until("the agent to ask for permission", || {
            let status = self.status(session_id);
            assert!(
                ["running", "needs_permission"].contains(&status.as_str()),
                "it ended without asking\n{}",
                self.transcript(session_id)
            );
            status == "needs_permission"
        });
    }

    /// The only place that polls. Fails when `is_met` does not hold within a turn's limit.
    #[expect(clippy::disallowed_methods, reason = "the backend is polled, with a limit")]
    pub fn wait_until(&self, awaited: &str, mut is_met: impl FnMut() -> bool) {
        let start = Instant::now();
        while !is_met() {
            assert!(
                start.elapsed() < TURN_LIMIT,
                "waited {TURN_LIMIT:?} for {awaited}"
            );
            std::thread::sleep(POLL_INTERVAL);
        }
    }

    fn answer_permissions(&self, session_id: &str, decision: &str) {
        for permission in Self::items(&self.history(session_id)["pending"]) {
            let request = json!({ "requestId": permission["id"], "decision": decision });
            self.call("resolve_permission_command", request);
        }
    }

    /// Stops the agent, which must be working. Its run is over when the command answers.
    pub fn stop(&self, session_id: &str) {
        let response = self.call("stop_session_command", json!({ "sessionId": session_id }));
        assert_eq!(response, json!({ "stopped": true }));
    }

    // ---- JSON

    pub fn items(list: &Value) -> Vec<Value> {
        list.as_array()
            .unwrap_or_else(|| panic!("not a list: {list}"))
            .clone()
    }

    pub fn text(value: &Value) -> String {
        value
            .as_str()
            .unwrap_or_else(|| panic!("not a text: {value}"))
            .to_string()
    }
}
