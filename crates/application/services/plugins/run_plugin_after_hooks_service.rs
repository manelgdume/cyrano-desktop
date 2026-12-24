use crate::request::{HookToolCall, RunPluginHooksServiceRequest};
#[cfg_attr(test, mockall_double::double)]
use crate::services::RunPluginHooksService;
use async_trait::async_trait;
use cyrano_domain::entities::FinishedToolCall;
use cyrano_domain::ports::RunAfterToolHooks;
use cyrano_domain::value_objects::HookEvent;
use cyrano_shared::errors::OrLog;
use std::sync::Arc;

/// What [`RunPluginAfterHooksService`] needs.
pub struct RunPluginAfterHooksServiceDeps {
    pub run_hooks: Arc<RunPluginHooksService>,
}

/// Runs the hooks for a tool call that worked, or for one that failed, with its output.
pub struct RunPluginAfterHooksService {
    deps: RunPluginAfterHooksServiceDeps,
}

impl RunPluginAfterHooksService {
    pub fn new(deps: RunPluginAfterHooksServiceDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl RunAfterToolHooks for RunPluginAfterHooksService {
    async fn execute<'a>(&self, finished: FinishedToolCall<'a>) {
        let FinishedToolCall { call, outcome } = finished;
        let event = if outcome.is_error {
            HookEvent::ToolFailed
        } else {
            HookEvent::PostToolUse
        };
        self.deps
            .run_hooks
            .execute(RunPluginHooksServiceRequest {
                event,
                session: call.session,
                root: call.root,
                tool: Some(HookToolCall {
                    name: call.name,
                    input: call.input,
                }),
                env: vec![("CYRANO_TOOL_OUTPUT".into(), outcome.content.clone())],
            })
            .await
            .or_log("run the hooks of a tool call");
    }
}

#[cfg(test)]
#[path = "run_plugin_after_hooks_service_tests.rs"]
mod tests;
