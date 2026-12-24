use crate::request::{
    GetToolSubjectServiceRequest, HookToolCall, RunHookCommandServiceRequest, RunPluginHooksServiceRequest,
};
use crate::services::GetToolSubjectService;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{ListActivePluginsService, RunHookCommandService};
use cyrano_domain::request::MatchHookServiceRequest;
use cyrano_domain::services::MatchHookService;
use cyrano_domain::value_objects::{HookEvent, PluginSpec};
use cyrano_shared::errors::OrLog;
use std::sync::Arc;

/// What [`RunPluginHooksService`] needs.
pub struct RunPluginHooksServiceDeps {
    pub active: Arc<ListActivePluginsService>,
    pub run_hook: Arc<RunHookCommandService>,
}

/// Runs the hooks of the plugins that are on for something that happened, one after another, with
/// what is known of it in their environment. The first that fails is an error, and the last to run,
/// when it can stop what was about to happen; any other failure is only noted.
pub struct RunPluginHooksService {
    deps: RunPluginHooksServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl RunPluginHooksService {
    pub fn new(deps: RunPluginHooksServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(&self, request: RunPluginHooksServiceRequest<'a>) -> Result<(), String> {
        let event = request.event;
        let target = request.tool.map(Self::target).unwrap_or_default();
        let hooks = self.matching_hooks(&request, &target).await?;
        let root = request.root;
        let env = Self::env(request, target);
        for (plugin, command) in hooks {
            let result = self
                .deps
                .run_hook
                .execute(RunHookCommandServiceRequest {
                    command: &command,
                    folder: root,
                    timeout_ms: Self::timeout_ms(event),
                    env: &env,
                })
                .await
                .map_err(|reason| format!("the hook \"{plugin}\" says: {reason}"));
            if event.can_block() {
                result?;
            } else {
                result.or_log("run a plugin hook");
            }
        }
        Ok(())
    }
}

impl RunPluginHooksService {
    /// Name and command of each hook for this event and, if it is about a tool, for that call.
    async fn matching_hooks(
        &self,
        request: &RunPluginHooksServiceRequest<'_>,
        target: &str,
    ) -> Result<Vec<(String, String)>, String> {
        let plugins = self
            .deps
            .active
            .execute()
            .await
            .map_err(|error| format!("the hooks could not be read ({error})"))?
            .plugins;
        Ok(plugins
            .into_iter()
            .filter_map(|plugin| match plugin.spec {
                PluginSpec::Hook {
                    event,
                    tools,
                    pattern,
                    command,
                } if event == request.event
                    && Self::is_for(&tools, pattern.as_deref(), request.tool, target) =>
                {
                    Some((plugin.name, command))
                }
                _ => None,
            })
            .collect())
    }

    fn is_for(tools: &[String], pattern: Option<&str>, tool: Option<HookToolCall<'_>>, target: &str) -> bool {
        tool.is_none_or(|tool| {
            MatchHookService::new()
                .execute(MatchHookServiceRequest {
                    tools,
                    pattern,
                    tool: tool.name,
                    target,
                })
                .matches
        })
    }

    /// The command it runs or the path it works on.
    fn target(tool: HookToolCall<'_>) -> String {
        let HookToolCall { name, input } = tool;
        GetToolSubjectService::new()
            .execute(GetToolSubjectServiceRequest { name, input })
            .subject
    }

    /// The agent waits for the hooks of its tool calls, so they get less time than one that
    /// prepares the files or checks the work.
    fn timeout_ms(event: HookEvent) -> u64 {
        if event.is_about_a_tool() {
            30_000
        } else {
            300_000
        }
    }

    fn env(request: RunPluginHooksServiceRequest<'_>, target: String) -> Vec<(String, String)> {
        let mut env: Vec<(String, String)> = vec![
            ("CYRANO_EVENT".into(), request.event.as_str().into()),
            (
                "CYRANO_SESSION_ID".into(),
                request.session.visible_id().to_string(),
            ),
            ("CYRANO_PROJECT_ID".into(), request.session.project_id.to_string()),
        ];
        if let Some(HookToolCall { name, input }) = request.tool {
            env.push(("CYRANO_TOOL".into(), name.into()));
            env.push(("CYRANO_TOOL_TARGET".into(), target));
            env.push(("CYRANO_TOOL_INPUT".into(), input.to_string()));
        }
        env.extend(request.env);
        env
    }
}

#[cfg(test)]
#[path = "run_plugin_hooks_service_tests.rs"]
mod tests;
