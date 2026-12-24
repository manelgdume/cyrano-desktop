use super::*;
use crate::services::MockRunPluginHooksService;
use cyrano_domain::entities::{ProjectId, Session, SessionId, ToolCallId};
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

#[tokio::test]
async fn the_hooks_get_the_call_and_may_block_it() {
    for (said, expected) in [
        (Ok(()), Ok(())),
        (Err("not on main".into()), Err("Blocked: not on main".to_string())),
    ] {
        let mut run_hooks = MockRunPluginHooksService::default();
        run_hooks
            .expect_execute()
            .withf(|request| {
                let tool = request.tool.unwrap();
                request.event == HookEvent::PreToolUse
                    && *request.session == session()
                    && (tool.name, request.root) == ("bash", "/code/api")
                    && *tool.input == json!({"command": "git push"})
                    && request.env.is_empty()
            })
            .times(1)
            .return_const(said);
        let service = RunPluginBeforeHooksService::new(RunPluginBeforeHooksServiceDeps {
            run_hooks: Arc::new(run_hooks),
        });

        let result = service
            .execute(ToolInvocation {
                id: ToolCallId(Uuid::nil()),
                session: &session(),
                root: "/code/api",
                name: "bash",
                input: &json!({"command": "git push"}),
            })
            .await;

        assert_eq!(result, expected);
    }
}
