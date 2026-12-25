use super::*;
use cyrano_domain::entities::{
    CommandOutput, DirEntry, GrepMatch, PluginId, ProcessOutput, ProjectId, Session, SessionId, Skill,
    ToolCallId, ToolInvocation, ToolOutcome,
};
use cyrano_domain::ports::{
    MockFileExists, MockGlobFiles, MockGrepFiles, MockListDirectory, MockListSkills, MockLocateSkillFiles,
    MockReadBinaryFile, MockReadCommandOutput, MockReadFile, MockReadSkillFile, MockRunProcess,
    MockRunSubagent, MockStartCommand, MockStopCommand, MockWriteFile,
};
use cyrano_domain::value_objects::{AgentRunEnd, CommandState, SkillUse, SubagentReport, TurnEnd};
use serde_json::{json, Value};
use time::OffsetDateTime;
use uuid::Uuid;

/// Each tool is known by the ports it reaches.
#[derive(Default)]
struct Mocks {
    read_file: MockReadFile,
    write_file: MockWriteFile,
    file_exists: MockFileExists,
    list_directory: MockListDirectory,
    glob: MockGlobFiles,
    grep: MockGrepFiles,
    run_process: MockRunProcess,
    read_command_output: MockReadCommandOutput,
    stop_command: MockStopCommand,
    run_subagent: MockRunSubagent,
    skills: MockListSkills,
}

impl Mocks {
    /// `/code/a.txt` is read.
    fn expect_read(&mut self) {
        self.read_file
            .expect_execute()
            .withf(|file| file.path == "/code/a.txt")
            .times(1)
            .returning(|_| Ok("one\n".into()));
    }

    /// `/code/a.txt` is left with this text.
    fn expect_written(&mut self, text: &'static str) {
        self.write_file
            .expect_execute()
            .withf(move |input| (input.path, input.content) == ("/code/a.txt", text))
            .times(1)
            .returning(|_| Ok(()));
    }

    fn factory(self) -> ToolFactory {
        ToolFactory::new(ToolFactoryDeps {
            read_file: Arc::new(self.read_file),
            read_binary_file: Arc::new(MockReadBinaryFile::default()),
            write_file: Arc::new(self.write_file),
            file_exists: Arc::new(self.file_exists),
            list_directory: Arc::new(self.list_directory),
            glob: Arc::new(self.glob),
            grep: Arc::new(self.grep),
            run_process: Arc::new(self.run_process),
            start_command: Arc::new(MockStartCommand::default()),
            read_command_output: Arc::new(self.read_command_output),
            stop_command: Arc::new(self.stop_command),
            run_subagent: Arc::new(self.run_subagent),
            skills: Arc::new(self.skills),
            read_skill_file: Arc::new(MockReadSkillFile::default()),
            locate_skill_files: Arc::new(MockLocateSkillFiles::default()),
        })
    }

    /// Runs the tool with that name.
    async fn run(self, name: &str, input: Value) -> ToolOutcome {
        let tool = self.factory().execute(ToolFactoryRequest { name }).tool.unwrap();
        let session = Session::new(
            SessionId(Uuid::nil()),
            ProjectId(Uuid::nil()),
            OffsetDateTime::UNIX_EPOCH,
        );
        let call = ToolInvocation {
            id: ToolCallId(Uuid::nil()),
            session: &session,
            root: "/code",
            name,
            input: &input,
        };
        tool.execute(call).await.unwrap()
    }
}

#[tokio::test]
async fn read_file_reads() {
    let mut mocks = Mocks::default();
    mocks.expect_read();

    let outcome = mocks.run("read_file", json!({"path": "a.txt"})).await;

    assert!(outcome.content.contains("one"), "{}", outcome.content);
}

#[tokio::test]
async fn edit_file_reads_and_writes() {
    let mut mocks = Mocks::default();
    mocks.expect_read();
    mocks.expect_written("two\n");
    let input = json!({"path": "a.txt", "old_string": "one", "new_string": "two"});

    let outcome = mocks.run("edit_file", input).await;

    assert!(!outcome.is_error, "{}", outcome.content);
}

#[tokio::test]
async fn write_file_looks_for_the_file_and_writes() {
    let mut mocks = Mocks::default();
    mocks
        .file_exists
        .expect_execute()
        .withf(|file| file.path == "/code/a.txt")
        .times(1)
        .returning(|_| Ok(false));
    mocks.expect_written("one\n");

    let outcome = mocks
        .run("write_file", json!({"path": "a.txt", "content": "one\n"}))
        .await;

    assert!(!outcome.is_error, "{}", outcome.content);
}

#[tokio::test]
async fn list_dir_lists_a_folder() {
    let mut mocks = Mocks::default();
    mocks
        .list_directory
        .expect_execute()
        .withf(|folder| folder.path == "/code/src")
        .times(1)
        .returning(|_| {
            Ok(vec![DirEntry {
                name: "main.rs".into(),
                is_dir: false,
                size: 1,
            }])
        });

    let outcome = mocks.run("list_dir", json!({"path": "src"})).await;

    assert!(outcome.content.contains("main.rs"), "{}", outcome.content);
}

#[tokio::test]
async fn glob_looks_for_files() {
    let mut mocks = Mocks::default();
    mocks
        .glob
        .expect_execute()
        .withf(|input| input.pattern == "*.rs")
        .times(1)
        .returning(|_| Ok(vec!["main.rs".into()]));

    let outcome = mocks.run("glob", json!({"pattern": "*.rs"})).await;

    assert_eq!(outcome.content, "main.rs");
}

#[tokio::test]
async fn grep_looks_inside_the_files() {
    let mut mocks = Mocks::default();
    mocks
        .grep
        .expect_execute()
        .withf(|input| input.pattern == "fn main")
        .times(1)
        .returning(|_| {
            Ok(vec![GrepMatch {
                path: "main.rs".into(),
                line: 1,
                text: "fn main() {}".into(),
            }])
        });

    let outcome = mocks.run("grep", json!({"pattern": "fn main"})).await;

    assert!(outcome.content.contains("fn main() {}"), "{}", outcome.content);
}

#[tokio::test]
async fn bash_runs_a_command() {
    let mut mocks = Mocks::default();
    mocks
        .run_process
        .expect_execute()
        .withf(|input| input.command == "make")
        .times(1)
        .returning(|_| {
            Ok(ProcessOutput {
                stdout: "built".into(),
                stderr: String::new(),
                exit_code: Some(0),
                timed_out: false,
            })
        });

    let outcome = mocks.run("bash", json!({"command": "make"})).await;

    assert!(outcome.content.contains("built"), "{}", outcome.content);
}

fn command_output() -> CommandOutput {
    CommandOutput {
        command: "pnpm dev".into(),
        text: "ready".into(),
        is_cut: false,
        state: CommandState::Running,
    }
}

#[tokio::test]
async fn read_command_output_reads_what_a_command_said() {
    let mut mocks = Mocks::default();
    mocks
        .read_command_output
        .expect_execute()
        .times(1)
        .returning(|_| Ok(command_output()));

    let outcome = mocks.run("read_command_output", json!({"command_id": 1})).await;

    assert!(outcome.content.contains("ready"), "{}", outcome.content);
}

#[tokio::test]
async fn stop_command_stops_a_command() {
    let mut mocks = Mocks::default();
    mocks
        .stop_command
        .expect_execute()
        .times(1)
        .returning(|_| Ok(command_output()));

    let outcome = mocks.run("stop_command", json!({"command_id": 1})).await;

    assert!(!outcome.is_error, "{}", outcome.content);
}

#[tokio::test]
async fn update_tasks_shows_the_tasks() {
    let tasks = json!({"tasks": [{"content": "Fix it", "status": "done"}]});

    let outcome = Mocks::default().run("update_tasks", tasks.clone()).await;

    assert_eq!(outcome.meta, tasks);
}

#[tokio::test]
async fn present_plan_ends_the_turn() {
    let outcome = Mocks::default()
        .run("present_plan", json!({"plan": "1. Fix it"}))
        .await;

    assert_eq!(outcome.ends_turn, Some(TurnEnd::PlanPresented));
}

#[test]
fn a_name_that_is_not_built_in_gives_none() {
    let factory = Mocks::default().factory();

    for name in ["mcp__github__search", "Bash", ""] {
        let response = factory.execute(ToolFactoryRequest { name });

        assert!(response.tool.is_none(), "{name}");
    }
}

#[tokio::test]
async fn spawn_agent_runs_a_subagent() {
    let mut mocks = Mocks::default();
    mocks.run_subagent.expect_execute().times(1).returning(|_| {
        Ok(SubagentReport {
            end: AgentRunEnd::Replied,
            text: Some("Found it.".into()),
            edited: false,
            tokens: 1,
        })
    });
    let input = json!({"title": "Look", "task": "Find it.", "access": "read"});

    let outcome = mocks.run("spawn_agent", input).await;

    assert_eq!(outcome.content, "Found it.");
}

#[tokio::test]
async fn use_skill_gives_the_instructions_of_a_skill() {
    let mut mocks = Mocks::default();
    mocks.skills.expect_execute().times(1).returning(|| {
        vec![Skill {
            id: PluginId(Uuid::nil()),
            name: "brief".into(),
            description: String::new(),
            content: "Be brief.".into(),
            applies: SkillUse::WhenRelevant,
            files: vec![],
        }]
    });

    let outcome = mocks.run("use_skill", json!({"name": "brief"})).await;

    assert_eq!(outcome.content, "Be brief.");
}
