use async_trait::async_trait;
use cyrano_domain::entities::{NewAttachment, ToolInvocation, ToolOutcome, WorkspacePath};
use cyrano_domain::ports::{ReadBinaryFile, ReadFile, RunTool};
use cyrano_domain::request::ResolveToolPathServiceRequest;
use cyrano_domain::services::ResolveToolPathService;
use cyrano_domain::value_objects::ToolArguments;
use serde_json::json;
use std::sync::Arc;

/// What [`ReadFileToolService`] needs.
pub struct ReadFileToolServiceDeps {
    pub read_file: Arc<dyn ReadFile>,
    pub read_binary_file: Arc<dyn ReadBinaryFile>,
}

/// `read_file`: numbered lines of a file, a page at a time, or a picture.
pub struct ReadFileToolService {
    deps: ReadFileToolServiceDeps,
}

/// Most lines one call returns.
const MAX_READ_LINES: usize = 2_000;

/// Files shown to the model as pictures. An SVG is text.
const PICTURES: [&str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];

impl ReadFileToolService {
    pub fn new(deps: ReadFileToolServiceDeps) -> Self {
        Self { deps }
    }

    /// `limit` lines from `offset` (1-based), numbered, with a hint when more follow or when
    /// the file ends before.
    fn numbered_lines(text: &str, offset: usize, limit: usize) -> String {
        let total = text.lines().count();
        if total == 0 {
            return "(empty file)".into();
        }
        if offset > total {
            return format!("(nothing from line {offset} on: the file has {total} lines)");
        }
        let mut numbered = String::new();
        for (index, line) in text.lines().enumerate().skip(offset - 1).take(limit) {
            numbered.push_str(&format!("{:>6}\t{}\n", index + 1, line));
        }
        let shown_end = (offset - 1).saturating_add(limit).min(total);
        if shown_end < total {
            numbered.push_str(&format!(
                "… {} more lines. Use offset={} to continue.\n",
                total - shown_end,
                shown_end + 1
            ));
        }
        numbered
    }

    fn is_picture(path: &str) -> bool {
        path.rsplit_once('.').is_some_and(|(_, extension)| {
            PICTURES
                .iter()
                .any(|picture| extension.eq_ignore_ascii_case(picture))
        })
    }

    async fn picture(&self, file: WorkspacePath<'_>, path: String) -> Result<ToolOutcome, String> {
        let data = self
            .deps
            .read_binary_file
            .execute(file)
            .await
            .map_err(|error| error.to_string())?;
        let content = format!("[Image {path}]");
        let meta = json!({ "path": path });
        Ok(ToolOutcome {
            images: vec![NewAttachment { name: path, data }],
            ..ToolOutcome::ok(content, meta)
        })
    }
}

#[async_trait]
impl RunTool for ReadFileToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let args = ToolArguments::new(call.input);
        let path = ResolveToolPathService::new().execute(ResolveToolPathServiceRequest {
            root: call.root,
            path: args.required_str("path")?,
        })?;
        let file = WorkspacePath {
            root: call.root,
            path: &path.absolute,
        };
        if Self::is_picture(&path.relative) {
            return self.picture(file, path.relative).await;
        }
        let text = self
            .deps
            .read_file
            .execute(file)
            .await
            .map_err(|e| e.to_string())?;
        let offset = args.optional_u64("offset").unwrap_or(1).max(1) as usize;
        let limit = args
            .optional_u64("limit")
            .map_or(MAX_READ_LINES, |lines| (lines as usize).min(MAX_READ_LINES));
        Ok(ToolOutcome::ok(
            Self::numbered_lines(&text, offset, limit),
            json!({ "path": path.relative, "lines": text.lines().count() }),
        ))
    }
}

#[cfg(test)]
#[path = "read_file_tool_service_tests.rs"]
mod tests;
