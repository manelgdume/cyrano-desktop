use crate::request::{HookToolCall, RunPluginHooksServiceRequest};
#[cfg_attr(test, mockall_double::double)]
use crate::services::RunPluginHooksService;
use async_trait::async_trait;
use cyrano_domain::entities::ToolInvocation;
use cyrano_domain::ports::RunBeforeToolHooks;
use cyrano_domain::value_objects::HookEvent;
use std::sync::Arc;

/// What [`RunPluginBeforeHooksService`] needs.
pub struct RunPluginBeforeHooksServiceDeps {
    pub run_hooks: Arc<RunPluginHooksService>,
}

/// Runs the hooks that wait for a tool call; one that fails blocks it, and so does not knowing
/// which hooks there are.
pub struct RunPluginBeforeHooksService {
    deps: RunPluginBeforeHooksServiceDeps,
}

impl RunPluginBeforeHooksService {
    pub fn new(deps: RunPluginBeforeHooksServiceDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl RunBeforeToolHooks for RunPluginBeforeHooksService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<(), String> {
        self.deps
            .run_hooks
            .execute(RunPluginHooksServiceRequest {
                event: HookEvent::PreToolUse,
                session: call.session,
                root: call.root,
                tool: Some(HookToolCall {
                    name: call.name,
                    input: call.input,
                }),
                env: Vec::new(),
            })
            .await
            .map_err(|reason| format!("Blocked: {reason}"))
    }
}

#[cfg(test)]
#[path = "run_plugin_before_hooks_service_tests.rs"]
mod tests;
