use crate::request::RunHookCommandServiceRequest;
use cyrano_domain::ports::{RunProcess, RunProcessInput};
use std::sync::Arc;

/// What [`RunHookCommandService`] needs.
pub struct RunHookCommandServiceDeps {
    pub process: Arc<dyn RunProcess>,
}

/// Runs a hook plugin's command. An error is why it failed: what it wrote to stderr, else to
/// stdout (capped).
pub struct RunHookCommandService {
    deps: RunHookCommandServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl RunHookCommandService {
    pub fn new(deps: RunHookCommandServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(&self, request: RunHookCommandServiceRequest<'a>) -> Result<(), String> {
        let RunHookCommandServiceRequest {
            command,
            folder,
            timeout_ms,
            env,
        } = request;
        let output = self
            .deps
            .process
            .execute(RunProcessInput {
                command,
                cwd: folder,
                timeout_ms,
                env,
            })
            .await
            .map_err(|error| error.to_string())?;
        if output.exit_code == Some(0) {
            return Ok(());
        }
        if output.timed_out {
            return Err("hook timed out".into());
        }
        let said = [&output.stderr, &output.stdout]
            .map(|text| text.trim())
            .into_iter()
            .find(|text| !text.is_empty());
        Err(said.map_or_else(
            || Self::silent_failure(output.exit_code),
            |reason| reason.chars().take(2000).collect(),
        ))
    }
}

impl RunHookCommandService {
    /// Why a hook that printed nothing failed.
    fn silent_failure(exit_code: Option<i32>) -> String {
        exit_code.map_or_else(
            || "it was killed".into(),
            |code| format!("it failed with exit code {code}"),
        )
    }
}

#[cfg(test)]
#[path = "run_hook_command_service_tests.rs"]
mod tests;
