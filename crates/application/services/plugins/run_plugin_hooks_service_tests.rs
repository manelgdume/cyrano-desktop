use super::*;
use crate::response::ListActivePluginsServiceResponse;
use crate::services::{MockListActivePluginsService, MockRunHookCommandService};
use cyrano_domain::entities::{Plugin, PluginId, ProjectId, Session, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use mockall::Sequence;
use serde_json::{json, Value};
use time::OffsetDateTime;
use uuid::Uuid;

/// It runs `name` as its command.
fn hook(name: &str, event: HookEvent, tools: &[&str], pattern: Option<&str>) -> Plugin {
    let spec = PluginSpec::Hook {
        event,
        tools: tools.iter().map(|tool| tool.to_string()).collect(),
        pattern: pattern.map(String::from),
        command: name.into(),
    };
    let id = PluginId(Uuid::nil());
    Plugin::new(id, name, "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap()
}

/// These commands run, in this order, and end like this.
fn runs(commands: &[&'static str], end: Result<(), String>) -> MockRunHookCommandService {
    let mut order = Sequence::new();
    let mut run_hook = MockRunHookCommandService::default();
    for command in commands.iter().copied() {
        run_hook
            .expect_execute()
            .withf(move |request| (request.command, request.folder) == (command, "/code/api"))
            .times(1)
            .in_sequence(&mut order)
            .return_const(end.clone());
    }
    run_hook
}

async fn run(
    plugins: Result<Vec<Plugin>, DomainError>,
    run_hook: MockRunHookCommandService,
    event: HookEvent,
    tool: Option<(&str, Value)>,
) -> Result<(), String> {
    let mut active = MockListActivePluginsService::default();
    active
        .expect_execute()
        .times(1)
        .return_once(|| Ok(ListActivePluginsServiceResponse { plugins: plugins? }));
    let service = RunPluginHooksService::new(RunPluginHooksServiceDeps {
        active: Arc::new(active),
        run_hook: Arc::new(run_hook),
    });
    // Of a subagent: the hooks know the session it works for.
    let session = Session {
        parent_id: Some(SessionId(Uuid::from_u128(1))),
        ..Session::new(
            SessionId(Uuid::from_u128(9)),
            ProjectId(Uuid::from_u128(2)),
            OffsetDateTime::UNIX_EPOCH,
        )
    };
    let request = RunPluginHooksServiceRequest {
        event,
        session: &session,
        root: "/code/api",
        tool: tool.as_ref().map(|(name, input)| HookToolCall { name, input }),
        env: vec![("EXTRA".into(), "1".into())],
    };
    service.execute(request).await
}

fn push() -> Option<(&'static str, Value)> {
    Some(("bash", json!({"command": "git push"})))
}

#[tokio::test]
async fn only_the_hooks_for_that_event_and_that_call_run() {
    let hooks = vec![
        hook("format", HookEvent::PostToolUse, &[], None),
        hook("log", HookEvent::PreToolUse, &[], None),
        hook("no-edits", HookEvent::PreToolUse, &["edit_file"], None),
        hook("no-pushes", HookEvent::PreToolUse, &["bash"], Some("git push")),
        hook("no-pulls", HookEvent::PreToolUse, &["bash"], Some("git pull")),
        hook("install", HookEvent::RunStarted, &[], None),
    ];
    for (event, tool, commands) in [
        (HookEvent::PreToolUse, push(), &["log", "no-pushes"][..]),
        (HookEvent::PostToolUse, push(), &["format"]),
        (HookEvent::RunStarted, None, &["install"]),
        (HookEvent::RunEnded, None, &[]),
    ] {
        let result = run(Ok(hooks.clone()), runs(commands, Ok(())), event, tool).await;

        assert_eq!(result, Ok(()), "{event}");
    }
}

/// And one for a run gets the time that installing dependencies takes.
#[tokio::test]
async fn a_hook_knows_what_happened_and_where() {
    let always = [
        ("CYRANO_SESSION_ID", "00000000-0000-0000-0000-000000000001"),
        ("CYRANO_PROJECT_ID", "00000000-0000-0000-0000-000000000002"),
    ];
    let of_the_call = [
        ("CYRANO_TOOL", "bash"),
        ("CYRANO_TOOL_TARGET", "git push"),
        ("CYRANO_TOOL_INPUT", r#"{"command":"git push"}"#),
    ];
    for (event, tool, timeout_ms, of_the_call) in [
        (HookEvent::ToolFailed, push(), 30_000, &of_the_call[..]),
        (HookEvent::RunEnded, None, 300_000, &[]),
    ] {
        let expected: Vec<(String, String)> = [("CYRANO_EVENT", event.as_str())]
            .iter()
            .chain(&always)
            .chain(of_the_call)
            .chain(&[("EXTRA", "1")])
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
        let mut run_hook = MockRunHookCommandService::default();
        run_hook
            .expect_execute()
            .withf(move |request| request.timeout_ms == timeout_ms && request.env == expected)
            .times(1)
            .returning(|_| Ok(()));

        let result = run(Ok(vec![hook("log", event, &[], None)]), run_hook, event, tool).await;

        assert_eq!(result, Ok(()), "{event}");
    }
}

#[tokio::test]
async fn before_a_call_the_first_hook_that_fails_is_the_last_to_run_and_says_why() {
    let event = HookEvent::PreToolUse;
    let hooks = vec![hook("No pushes", event, &[], None), hook("log", event, &[], None)];
    let run_hook = runs(&["No pushes"], Err("not on main".into()));

    let result = run(Ok(hooks), run_hook, event, push()).await;

    assert_eq!(result, Err("the hook \"No pushes\" says: not on main".into()));
}

#[tokio::test]
async fn once_it_has_happened_every_hook_runs_even_after_one_that_fails() {
    for event in HookEvent::ALL.into_iter().filter(|event| !event.can_block()) {
        let hooks = vec![hook("format", event, &[], None), hook("log", event, &[], None)];
        let run_hook = runs(&["format", "log"], Err("no shell".into()));

        let result = run(Ok(hooks), run_hook, event, push()).await;

        assert_eq!(result, Ok(()), "{event}");
    }
}

/// One of them could be there to stop this very call.
#[tokio::test]
async fn hooks_that_can_not_be_read_are_an_error() {
    let unread = Err(DomainError::new(ErrorKind::Unavailable, "disk full"));

    let result = run(
        unread,
        MockRunHookCommandService::default(),
        HookEvent::PreToolUse,
        push(),
    )
    .await;

    assert_eq!(result, Err("the hooks could not be read (disk full)".into()));
}
