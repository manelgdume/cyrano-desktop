use async_trait::async_trait;
use cyrano_domain::entities::{ToolInvocation, ToolOutcome, WorkspacePath};
use cyrano_domain::ports::{FileExists, ReadFile, RunTool, WriteFile, WriteFileInput};
use cyrano_domain::request::{CalculateLineDiffServiceRequest, ResolveToolPathServiceRequest};
use cyrano_domain::services::{CalculateLineDiffService, ResolveToolPathService};
use cyrano_domain::value_objects::ToolArguments;
use serde_json::{json, Value};
use std::sync::Arc;

/// What [`WriteFileToolService`] needs.
pub struct WriteFileToolServiceDeps {
    pub file_exists: Arc<dyn FileExists>,
    pub read_file: Arc<dyn ReadFile>,
    pub write_file: Arc<dyn WriteFile>,
}

/// What was at the path before the write.
enum Previous {
    Nothing,
    Text(String),
    /// A file with no text to compare with (binary, too big, no permission), and why.
    Unreadable(String),
}

/// `write_file`: creates a file or replaces all of it.
pub struct WriteFileToolService {
    deps: WriteFileToolServiceDeps,
}

impl WriteFileToolService {
    pub fn new(deps: WriteFileToolServiceDeps) -> Self {
        Self { deps }
    }

    async fn previous(&self, file: WorkspacePath<'_>) -> Result<Previous, String> {
        let exists = self
            .deps
            .file_exists
            .execute(file)
            .await
            .map_err(|e| e.to_string())?;
        if !exists {
            return Ok(Previous::Nothing);
        }
        Ok(match self.deps.read_file.execute(file).await {
            Ok(text) => Previous::Text(text),
            Err(error) => Previous::Unreadable(error.to_string()),
        })
    }

    /// What the model and the user are told about the write.
    fn outcome(path: &str, previous: &Previous, content: &str) -> ToolOutcome {
        let lines = content.lines().count();
        match previous {
            Previous::Nothing => ToolOutcome::ok(
                format!("Created {path} ({lines} lines)."),
                Self::changes(path, "", content, true),
            ),
            Previous::Text(before) => ToolOutcome::ok(
                format!("Overwrote {path} ({lines} lines)."),
                Self::changes(path, before, content, false),
            ),
            Previous::Unreadable(reason) => ToolOutcome::ok(
                format!(
                    "Overwrote {path} ({lines} lines). There is no diff: its previous content could not be read ({reason})."
                ),
                json!({ "path": path, "created": false }),
            ),
        }
    }

    /// The details of the ToolCard, with the diff.
    fn changes(path: &str, before: &str, content: &str, created: bool) -> Value {
        let diff = CalculateLineDiffService::new()
            .execute(CalculateLineDiffServiceRequest {
                old: before,
                new: content,
                context: 2,
            })
            .diff;
        json!({ "path": path, "created": created, "added": diff.added, "removed": diff.removed, "hunks": diff.hunks })
    }
}

#[async_trait]
impl RunTool for WriteFileToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let args = ToolArguments::new(call.input);
        let path = ResolveToolPathService::new().execute(ResolveToolPathServiceRequest {
            root: call.root,
            path: args.required_str("path")?,
        })?;
        let content = args.required_str("content")?;
        let file = WorkspacePath {
            root: call.root,
            path: &path.absolute,
        };
        let previous = self.previous(file).await?;
        self.deps
            .write_file
            .execute(WriteFileInput {
                root: call.root,
                path: &path.absolute,
                content,
            })
            .await
            .map_err(|e| e.to_string())?;
        Ok(Self::outcome(&path.relative, &previous, content))
    }
}

#[cfg(test)]
#[path = "write_file_tool_service_tests.rs"]
mod tests;
