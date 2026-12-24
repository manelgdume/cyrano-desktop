use async_trait::async_trait;
use cyrano_domain::entities::{ToolInvocation, ToolOutcome};
use cyrano_domain::ports::{GlobFiles, GlobFilesInput, RunTool};
use cyrano_domain::value_objects::ToolArguments;
use serde_json::json;
use std::sync::Arc;

/// What [`GlobFilesToolService`] needs.
pub struct GlobFilesToolServiceDeps {
    pub glob: Arc<dyn GlobFiles>,
}

/// `glob`: files whose path matches a pattern.
pub struct GlobFilesToolService {
    deps: GlobFilesToolServiceDeps,
}

const MAX_FILES: usize = 500;

impl GlobFilesToolService {
    pub fn new(deps: GlobFilesToolServiceDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl RunTool for GlobFilesToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let pattern = ToolArguments::new(call.input).required_str("pattern")?;
        let files = self
            .deps
            .glob
            .execute(GlobFilesInput {
                root: call.root,
                pattern,
                limit: MAX_FILES,
            })
            .await
            .map_err(|e| e.to_string())?;
        let content = if files.is_empty() {
            "No files found.".to_string()
        } else {
            files.join("\n")
        };
        Ok(ToolOutcome::ok(
            content,
            json!({ "pattern": pattern, "matches": files.len() }),
        ))
    }
}

#[cfg(test)]
#[path = "glob_files_tool_service_tests.rs"]
mod tests;
