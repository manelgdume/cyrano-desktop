use async_trait::async_trait;
use cyrano_domain::entities::{ToolInvocation, ToolOutcome, WorkspacePath};
use cyrano_domain::ports::{ReadFile, RunTool, WriteFile, WriteFileInput};
use cyrano_domain::request::{CalculateLineDiffServiceRequest, ResolveToolPathServiceRequest};
use cyrano_domain::services::{CalculateLineDiffService, ResolveToolPathService};
use cyrano_domain::value_objects::ToolArguments;
use serde_json::json;
use std::sync::Arc;

/// What [`EditFileToolService`] needs.
pub struct EditFileToolServiceDeps {
    pub read_file: Arc<dyn ReadFile>,
    pub write_file: Arc<dyn WriteFile>,
}

/// `edit_file`: replaces an exact piece of text in a file.
pub struct EditFileToolService {
    deps: EditFileToolServiceDeps,
}

impl EditFileToolService {
    pub fn new(deps: EditFileToolServiceDeps) -> Self {
        Self { deps }
    }

    /// Files with CRLF endings: the model's LF text is matched against them too, unless those
    /// lines are there with LF (a file can have both).
    fn match_line_endings(file: &str, old: &str, new: &str) -> (String, String) {
        let as_written = old.contains('\n') && file.contains(old);
        if file.contains("\r\n") && !old.contains("\r\n") && !as_written {
            (old.replace('\n', "\r\n"), new.replace('\n', "\r\n"))
        } else {
            (old.to_string(), new.to_string())
        }
    }

    /// The text after the replacement and how many matches it had. `old` must match once,
    /// unless every match is to be replaced.
    fn replace(
        text: &str,
        old: &str,
        new: &str,
        replace_all: bool,
        path: &str,
    ) -> Result<(String, usize), String> {
        match (text.matches(old).count(), replace_all) {
            (0, _) => Err(format!(
                "`old_string` was not found in {path}. Read the file and copy the text exactly."
            )),
            (count, false) if count > 1 => Err(format!(
                "`old_string` matches {count} times in {path}. Add surrounding lines to make it unique, or set replace_all."
            )),
            (count, _) => Ok((text.replace(old, new), count)),
        }
    }

    /// What the model and the user are told about the edit.
    fn outcome(path: &str, before: &str, after: &str, count: usize) -> ToolOutcome {
        let diff = CalculateLineDiffService::new()
            .execute(CalculateLineDiffServiceRequest {
                old: before,
                new: after,
                context: 2,
            })
            .diff;
        ToolOutcome::ok(
            format!(
                "Edited {path} ({} replacement{}).",
                count.max(1),
                if count > 1 { "s" } else { "" }
            ),
            json!({ "path": path, "added": diff.added, "removed": diff.removed, "hunks": diff.hunks }),
        )
    }
}

#[async_trait]
impl RunTool for EditFileToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let args = ToolArguments::new(call.input);
        let path = ResolveToolPathService::new().execute(ResolveToolPathServiceRequest {
            root: call.root,
            path: args.required_str("path")?,
        })?;
        let old_string = args.required_str("old_string")?;
        let new_string = args.required_str("new_string")?;
        if old_string.is_empty() {
            return Err("`old_string` must not be empty; use write_file to create a file.".into());
        }
        let file = WorkspacePath {
            root: call.root,
            path: &path.absolute,
        };
        let before = self
            .deps
            .read_file
            .execute(file)
            .await
            .map_err(|e| e.to_string())?;
        let (old, new) = Self::match_line_endings(&before, old_string, new_string);
        let replace_all = args.optional_bool("replace_all").unwrap_or(false);
        let (after, count) = Self::replace(&before, &old, &new, replace_all, &path.relative)?;
        self.deps
            .write_file
            .execute(WriteFileInput {
                root: call.root,
                path: &path.absolute,
                content: &after,
            })
            .await
            .map_err(|e| e.to_string())?;
        Ok(Self::outcome(&path.relative, &before, &after, count))
    }
}

#[cfg(test)]
#[path = "edit_file_tool_service_tests.rs"]
mod tests;
