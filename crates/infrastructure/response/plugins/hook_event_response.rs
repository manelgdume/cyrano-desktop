use cyrano_domain::value_objects::HookEvent;
use serde::Serialize;

/// When a hook runs.
#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum HookEventResponse {
    RunStarted,
    PreToolUse,
    PostToolUse,
    ToolFailed,
    PermissionRequested,
    RunEnded,
}

impl From<HookEvent> for HookEventResponse {
    fn from(event: HookEvent) -> Self {
        match event {
            HookEvent::RunStarted => Self::RunStarted,
            HookEvent::PreToolUse => Self::PreToolUse,
            HookEvent::PostToolUse => Self::PostToolUse,
            HookEvent::ToolFailed => Self::ToolFailed,
            HookEvent::PermissionRequested => Self::PermissionRequested,
            HookEvent::RunEnded => Self::RunEnded,
        }
    }
}
