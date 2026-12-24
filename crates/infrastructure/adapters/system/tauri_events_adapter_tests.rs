use super::*;
use cyrano_domain::entities::{AgentRun, AgentRunId, MessageId, SessionId, TerminalId};
use serde_json::{json, Value};
use std::sync::mpsc::channel;
use tauri::test::MockRuntime;
use tauri::Listener;
use time::OffsetDateTime;
use uuid::Uuid;

/// What the UI hears of an event, by the name it listens to.
fn heard(name: &str, event: DomainEvent) -> Value {
    let app = tauri::test::mock_app();
    crate::ipc::specta_builder::<MockRuntime>()
        .mount_events(&app)
        .unwrap();
    let (sender, heard) = channel();
    app.listen_any(name, move |event| {
        sender.send(event.payload().to_string()).unwrap();
    });
    let adapter = TauriEventsAdapter::new(TauriEventsAdapterDeps {
        app: app.handle().clone(),
    });

    adapter.execute(event);

    serde_json::from_str(&heard.try_recv().unwrap()).unwrap()
}

#[test]
fn each_event_goes_with_its_name_and_what_it_tells() {
    let id = Uuid::nil();
    let run = AgentRun::new(
        AgentRunId(id),
        SessionId(id),
        MessageId(id),
        OffsetDateTime::UNIX_EPOCH,
    );
    for (name, event, expected) in [
        (
            "agent-run-updated-event-response",
            DomainEvent::AgentRunUpdated(run),
            json!({"run": {
                "id": id,
                "sessionId": id,
                "promptId": id,
                "status": "queued",
                "end": null,
                "contextTokens": 0,
                "updatedAt": "1970-01-01T00:00:00Z",
            }}),
        ),
        (
            "terminal-exited-event-response",
            DomainEvent::TerminalExited {
                terminal_id: TerminalId(id),
                code: Some(3),
            },
            json!({"terminalId": id, "code": 3}),
        ),
    ] {
        assert_eq!(heard(name, event), expected, "{name}");
    }
}
