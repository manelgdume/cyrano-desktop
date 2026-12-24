use async_trait::async_trait;
use cyrano_domain::entities::{DirEntry, ToolInvocation, ToolOutcome, WorkspacePath};
use cyrano_domain::ports::{ListDirectory, RunTool};
use cyrano_domain::request::ResolveToolPathServiceRequest;
use cyrano_domain::services::ResolveToolPathService;
use cyrano_domain::value_objects::ToolArguments;
use serde_json::json;
use std::sync::Arc;

/// What [`ListDirectoryToolService`] needs.
pub struct ListDirectoryToolServiceDeps {
    pub list_directory: Arc<dyn ListDirectory>,
}

/// `list_dir`: a folder's entries, folders first.
pub struct ListDirectoryToolService {
    deps: ListDirectoryToolServiceDeps,
}

impl ListDirectoryToolService {
    pub fn new(deps: ListDirectoryToolServiceDeps) -> Self {
        Self { deps }
    }

    /// One entry per line, folders first and ending in `/`.
    fn listing(entries: &mut [DirEntry]) -> String {
        entries.sort_by(|left, right| right.is_dir.cmp(&left.is_dir).then(left.name.cmp(&right.name)));
        if entries.is_empty() {
            return "(empty directory)".into();
        }
        entries
            .iter()
            .map(|entry| {
                if entry.is_dir {
                    format!("{}/", entry.name)
                } else {
                    entry.name.clone()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[async_trait]
impl RunTool for ListDirectoryToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let args = ToolArguments::new(call.input);
        let path = ResolveToolPathService::new().execute(ResolveToolPathServiceRequest {
            root: call.root,
            path: args.optional_str("path").unwrap_or("."),
        })?;
        let mut entries = self
            .deps
            .list_directory
            .execute(WorkspacePath {
                root: call.root,
                path: &path.absolute,
            })
            .await
            .map_err(|e| e.to_string())?;
        Ok(ToolOutcome::ok(
            Self::listing(&mut entries),
            json!({ "path": path.relative, "entries": entries.len() }),
        ))
    }
}

#[cfg(test)]
#[path = "list_directory_tool_service_tests.rs"]
mod tests;
