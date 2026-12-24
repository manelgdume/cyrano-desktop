use super::*;
use crate::services::MockRunPluginHooksService;
use cyrano_domain::entities::{ProjectId, Session, SessionId, ToolCallId, ToolInvocation, ToolOutcome};
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

fn session() -> Session {
    Session::new(
        SessionId(Uuid::from_u128(1)),
        ProjectId(Uuid::nil()),
        OffsetDateTime::UNIX_EPOCH,
    )
}

/// Whatever comes of the hooks: the tool has already run.
#[tokio::test]
async fn a_call_that_worked_and_one_that_failed_have_their_own_hooks_with_the_output() {
    for (outcome, event) in [
        (ToolOutcome::ok("done", json!({})), HookEvent::PostToolUse),
        (ToolOutcome::error("no such file"), HookEvent::ToolFailed),
    ] {
        let env = [("CYRANO_TOOL_OUTPUT".to_string(), outcome.content.clone())];
        let mut run_hooks = MockRunPluginHooksService::default();
        run_hooks
            .expect_execute()
            .withf(move |request| {
                let tool = request.tool.unwrap();
                request.event == event
                    && *request.session == session()
                    && (tool.name, request.root) == ("edit_file", "/code")
                    && *tool.input == json!({"path": "a.rs"})
                    && request.env == env
            })
            .times(1)
            .returning(|_| Err("the hooks could not be read".into()));
        let service = RunPluginAfterHooksService::new(RunPluginAfterHooksServiceDeps {
            run_hooks: Arc::new(run_hooks),
        });
        let call = ToolInvocation {
            id: ToolCallId(Uuid::nil()),
            session: &session(),
            root: "/code",
            name: "edit_file",
            input: &json!({"path": "a.rs"}),
        };

        service
            .execute(FinishedToolCall {
                call,
                outcome: &outcome,
            })
            .await;
    }
}
