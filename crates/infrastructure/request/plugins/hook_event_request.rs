use cyrano_domain::value_objects::HookEvent;
use serde::Deserialize;

/// When a hook runs.
#[derive(Debug, Clone, Copy, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum HookEventRequest {
    RunStarted,
    PreToolUse,
    PostToolUse,
    ToolFailed,
    PermissionRequested,
    RunEnded,
}

impl From<HookEventRequest> for HookEvent {
    fn from(event: HookEventRequest) -> Self {
        match event {
            HookEventRequest::RunStarted => Self::RunStarted,
            HookEventRequest::PreToolUse => Self::PreToolUse,
            HookEventRequest::PostToolUse => Self::PostToolUse,
            HookEventRequest::ToolFailed => Self::ToolFailed,
            HookEventRequest::PermissionRequested => Self::PermissionRequested,
            HookEventRequest::RunEnded => Self::RunEnded,
        }
    }
}
