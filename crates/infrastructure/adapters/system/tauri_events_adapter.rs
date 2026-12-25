use crate::response::{
    AgentActivityChangedEventResponse, AgentRunUpdatedEventResponse, AssistantDeltaEventResponse,
    ChangesUpdatedEventResponse, MessageAddedEventResponse, PermissionRequestedEventResponse,
    PermissionResolvedEventResponse, PluginsUpdatedEventResponse, SessionUpdatedEventResponse,
    TerminalExitedEventResponse, TerminalOutputEventResponse, ToolCallUpdatedEventResponse,
};
use cyrano_domain::ports::EmitEvent;
use cyrano_domain::value_objects::DomainEvent;
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

/// What [`TauriEventsAdapter`] needs.
pub struct TauriEventsAdapterDeps<R: Runtime> {
    pub app: AppHandle<R>,
}

/// Tells the UI what happened, as typed Tauri events for every window.
pub struct TauriEventsAdapter<R: Runtime> {
    deps: TauriEventsAdapterDeps<R>,
}

impl<R: Runtime> TauriEventsAdapter<R> {
    pub fn new(deps: TauriEventsAdapterDeps<R>) -> Self {
        Self { deps }
    }
}

impl<R: Runtime> EmitEvent for TauriEventsAdapter<R> {
    #[expect(clippy::too_many_lines, reason = "one arm per event")]
    fn execute(&self, event: DomainEvent) {
        let app = &self.deps.app;
        // A closed window is not an error for the agent.
        let _ = match event {
            DomainEvent::SessionUpdated(session) => SessionUpdatedEventResponse {
                session: session.into(),
            }
            .emit(app),
            DomainEvent::AgentRunUpdated(run) => AgentRunUpdatedEventResponse { run: run.into() }.emit(app),
            DomainEvent::AssistantDelta {
                session_id,
                kind,
                text,
            } => AssistantDeltaEventResponse {
                session_id: session_id.to_string(),
                kind: kind.into(),
                text,
            }
            .emit(app),
            DomainEvent::AgentActivityChanged { session_id, activity } => AgentActivityChangedEventResponse {
                session_id: session_id.to_string(),
                activity: activity.into(),
            }
            .emit(app),
            DomainEvent::MessageAdded(message) => MessageAddedEventResponse {
                message: message.into(),
            }
            .emit(app),
            DomainEvent::ToolCallUpdated(call) => {
                ToolCallUpdatedEventResponse { call: call.into() }.emit(app)
            }
            DomainEvent::PermissionRequested(request) => PermissionRequestedEventResponse {
                request: request.into(),
            }
            .emit(app),
            DomainEvent::PermissionResolved {
                session_id,
                request_id,
            } => PermissionResolvedEventResponse {
                session_id: session_id.to_string(),
                request_id: request_id.to_string(),
            }
            .emit(app),
            DomainEvent::ChangesUpdated {
                project_id,
                session_id,
            } => ChangesUpdatedEventResponse {
                project_id: project_id.to_string(),
                session_id: session_id.map(|s| s.to_string()),
            }
            .emit(app),
            DomainEvent::TerminalOutput { terminal_id, data } => TerminalOutputEventResponse {
                terminal_id: terminal_id.to_string(),
                data,
            }
            .emit(app),
            DomainEvent::TerminalExited { terminal_id, code } => TerminalExitedEventResponse {
                terminal_id: terminal_id.to_string(),
                code,
            }
            .emit(app),
            DomainEvent::PluginsUpdated => PluginsUpdatedEventResponse.emit(app),
        };
    }
}

#[cfg(test)]
#[path = "tauri_events_adapter_tests.rs"]
mod tests;
