use async_trait::async_trait;
use cyrano_domain::entities::{GrepMatch, ToolInvocation, ToolOutcome};
use cyrano_domain::ports::{GrepFiles, GrepFilesInput, RunTool};
use cyrano_domain::value_objects::ToolArguments;
use serde_json::json;
use std::collections::BTreeSet;
use std::sync::Arc;

/// What [`GrepFilesToolService`] needs.
pub struct GrepFilesToolServiceDeps {
    pub grep: Arc<dyn GrepFiles>,
}

/// `grep`: lines matching a regular expression, as `path:line: text`.
pub struct GrepFilesToolService {
    deps: GrepFilesToolServiceDeps,
}

const MAX_MATCHES: usize = 300;

impl GrepFilesToolService {
    pub fn new(deps: GrepFilesToolServiceDeps) -> Self {
        Self { deps }
    }

    fn report(matches: &[GrepMatch]) -> String {
        if matches.is_empty() {
            return "No matches.".into();
        }
        matches
            .iter()
            .map(|found| format!("{}:{}: {}", found.path, found.line, found.text.trim_end()))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[async_trait]
impl RunTool for GrepFilesToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let args = ToolArguments::new(call.input);
        let pattern = args.required_str("pattern")?;
        let matches = self
            .deps
            .grep
            .execute(GrepFilesInput {
                root: call.root,
                pattern,
                include: args.optional_str("include"),
                limit: MAX_MATCHES,
            })
            .await
            .map_err(|e| e.to_string())?;
        let files: BTreeSet<_> = matches.iter().map(|found| found.path.as_str()).collect();
        Ok(ToolOutcome::ok(
            Self::report(&matches),
            json!({ "pattern": pattern, "matches": matches.len(), "files": files.len() }),
        ))
    }
}

#[cfg(test)]
#[path = "grep_files_tool_service_tests.rs"]
mod tests;
