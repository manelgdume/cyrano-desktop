use super::*;
use crate::factories::MockToolFactory;
use crate::response::ToolFactoryResponse;
use cyrano_domain::entities::{ProjectId, SessionId, ToolCallId};
use cyrano_domain::ports::{
    MockCallExternalTool, MockRunAfterToolHooks, MockRunBeforeToolHooks, MockRunTool, RunTool,
};
use mockall::Sequence;
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));

#[derive(Default)]
struct Mocks {
    tools: MockToolFactory,
    external: MockCallExternalTool,
    before: MockRunBeforeToolHooks,
    after: MockRunAfterToolHooks,
}

impl Mocks {
    /// The hooks let the call run, and then see `content`.
    fn with_hooks(content: &str) -> Self {
        let content = content.to_string();
        let mut mocks = Self::default();
        mocks
            .before
            .expect_execute()
            .withf(is_the_call)
            .times(1)
            .returning(|_| Ok(()));
        mocks
            .after
            .expect_execute()
            .withf(move |finished| is_the_call(&finished.call) && finished.outcome.content == content)
            .times(1)
            .return_const(());
        mocks
    }

    /// The built-in tool with the name of the call, if there is one.
    fn expect_built_in(&mut self, tool: Option<MockRunTool>) {
        let tool = tool.map(|tool| Arc::new(tool) as Arc<dyn RunTool>);
        self.tools
            .expect_execute()
            .withf(|request| request.name == "make")
            .times(1)
            .return_once(|_| ToolFactoryResponse { tool });
    }

    /// Calls `make` with this input: what the model gets back.
    async fn call(self, input: &Value) -> ToolOutcome {
        let service = ExecuteToolService::new(ExecuteToolServiceDeps {
            tools: Arc::new(self.tools),
            external: Arc::new(self.external),
            before: Arc::new(self.before),
            after: Arc::new(self.after),
        });
        let (project_id, now) = (ProjectId(Uuid::nil()), OffsetDateTime::UNIX_EPOCH);
        let context = ToolContext {
            project: &Project::new(project_id, "app", "/code", now).unwrap(),
            session: &Session::new(SESSION, project_id, now),
            root: "/wt/a",
        };
        let request = ExecuteToolServiceRequest {
            id: ToolCallId(Uuid::nil()),
            context,
            name: "make",
            input,
        };
        service.execute(request).await.outcome
    }
}

fn target() -> Value {
    json!({"target": "all"})
}

/// `make` with `target()`, in the session's folder.
fn is_the_call(call: &ToolInvocation<'_>) -> bool {
    call.session.id == SESSION && call.root == "/wt/a" && call.name == "make" && *call.input == target()
}

/// A tool that ends like this.
fn tool(result: Result<ToolOutcome, String>) -> MockRunTool {
    let mut tool = MockRunTool::default();
    tool.expect_execute()
        .withf(is_the_call)
        .times(1)
        .return_once(|_| result);
    tool
}

#[tokio::test]
async fn a_built_in_tool_runs_between_the_hooks() {
    let built = ToolOutcome::ok("built", json!({"files": 2}));
    let mut order = Sequence::new();
    let mut mocks = Mocks::default();
    mocks
        .before
        .expect_execute()
        .times(1)
        .in_sequence(&mut order)
        .returning(|_| Ok(()));
    let mut make = MockRunTool::default();
    make.expect_execute()
        .withf(is_the_call)
        .times(1)
        .in_sequence(&mut order)
        .return_const(Ok(built.clone()));
    mocks
        .after
        .expect_execute()
        .times(1)
        .in_sequence(&mut order)
        .return_const(());
    mocks.expect_built_in(Some(make));

    let outcome = mocks.call(&target()).await;

    assert_eq!(outcome, built);
}

#[tokio::test]
async fn a_tool_that_is_not_built_in_is_a_plugins() {
    let found = ToolOutcome::ok("3 issues", Value::Null);
    let mut mocks = Mocks::with_hooks("3 issues");
    mocks.expect_built_in(None);
    mocks
        .external
        .expect_execute()
        .withf(is_the_call)
        .times(1)
        .return_const(Some(found.clone()));

    let outcome = mocks.call(&target()).await;

    assert_eq!(outcome, found);
}

#[tokio::test]
async fn a_tool_that_nobody_has_tells_the_model_and_the_hooks() {
    let mut mocks = Mocks::with_hooks("Unknown tool `make`.");
    mocks.expect_built_in(None);
    mocks.external.expect_execute().times(1).return_const(None);

    let outcome = mocks.call(&target()).await;

    assert_eq!(outcome, ToolOutcome::error("Unknown tool `make`."));
}

#[tokio::test]
async fn a_tool_that_fails_tells_the_model_and_the_hooks() {
    let mut mocks = Mocks::with_hooks("no shell");
    mocks.expect_built_in(Some(tool(Err("no shell".into()))));

    let outcome = mocks.call(&target()).await;

    assert_eq!(outcome, ToolOutcome::error("no shell"));
}

#[tokio::test]
async fn a_call_that_a_hook_blocks_does_not_run() {
    let mut mocks = Mocks::default();
    mocks
        .before
        .expect_execute()
        .times(1)
        .returning(|_| Err("no builds today".into()));

    let outcome = mocks.call(&target()).await;

    assert_eq!(outcome, ToolOutcome::error("no builds today"));
}

#[tokio::test]
async fn a_call_without_a_proper_input_does_not_reach_the_hooks() {
    for (input, reason) in [
        (json!("all"), "Tool input must be a JSON object."),
        (
            ToolArguments::from_invalid_json("{\"targ"),
            "The tool input was not valid JSON: {\"targ",
        ),
    ] {
        let outcome = Mocks::default().call(&input).await;

        assert_eq!(outcome, ToolOutcome::error(reason));
    }
}

#[tokio::test]
async fn a_long_output_is_cut_between_characters() {
    // `ñ` takes two bytes: the limit falls in the middle of one.
    for (printed, kept) in [
        ("a".repeat(MAX_OUTPUT), None),
        ("a".repeat(MAX_OUTPUT + 1), Some("a".repeat(MAX_OUTPUT))),
        (
            format!("a{}", "ñ".repeat(MAX_OUTPUT)),
            Some(format!("a{}", "ñ".repeat(MAX_OUTPUT / 2 - 1))),
        ),
    ] {
        let cut = kept.map(|kept| format!("{kept}\n… [output truncated]"));
        let expected = cut.unwrap_or_else(|| printed.clone());
        let mut mocks = Mocks::with_hooks(&expected);
        mocks.expect_built_in(Some(tool(Ok(ToolOutcome::ok(printed, Value::Null)))));

        let outcome = mocks.call(&target()).await;

        assert!(outcome.content == expected, "{} bytes", outcome.content.len());
    }
}
