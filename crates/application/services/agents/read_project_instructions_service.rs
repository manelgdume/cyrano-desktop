use crate::request::ReadProjectInstructionsServiceRequest;
use crate::response::ReadProjectInstructionsServiceResponse;
use cyrano_domain::entities::{InstructionsFile, WorkspacePath};
use cyrano_domain::ports::ReadFile;
use std::sync::Arc;

/// What [`ReadProjectInstructionsService`] needs.
pub struct ReadProjectInstructionsServiceDeps {
    pub read_file: Arc<dyn ReadFile>,
}

/// What the project tells the agents that work in it: `AGENTS.md` and `CLAUDE.md`, from the folder
/// the agent works in.
pub struct ReadProjectInstructionsService {
    deps: ReadProjectInstructionsServiceDeps,
}

/// `AGENTS.md` first: projects with both often point one at the other.
const FILES: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];

/// Characters of each file that reach the model.
const MAX_CHARS: usize = 40_000;

#[cfg_attr(test, mockall::automock)]
impl ReadProjectInstructionsService {
    pub fn new(deps: ReadProjectInstructionsServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: ReadProjectInstructionsServiceRequest<'a>,
    ) -> ReadProjectInstructionsServiceResponse {
        let ReadProjectInstructionsServiceRequest { workdir } = request;
        let mut files: Vec<InstructionsFile> = Vec::new();
        for name in FILES {
            // Most projects have one or none: a file that can not be read is one they do not have.
            let file = WorkspacePath {
                root: workdir,
                path: &format!("{workdir}/{name}"),
            };
            let Ok(text) = self.deps.read_file.execute(file).await else {
                continue;
            };
            let content = Self::own_content(&text, &files);
            if !content.is_empty() {
                files.push(InstructionsFile {
                    name: name.into(),
                    content: Self::cut(content),
                });
            }
        }
        ReadProjectInstructionsServiceResponse { files }
    }
}

impl ReadProjectInstructionsService {
    /// What a file adds to those already read: nothing if it is a copy of one, or only names it
    /// (`@AGENTS.md`).
    fn own_content(text: &str, read: &[InstructionsFile]) -> String {
        let text = text.trim();
        if read.iter().any(|file| file.content == text) {
            return String::new();
        }
        let mentions: Vec<String> = read.iter().map(|file| format!("@{}", file.name)).collect();
        text.lines()
            .filter(|line| !mentions.iter().any(|mention| mention == line.trim()))
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string()
    }

    fn cut(content: String) -> String {
        match content.char_indices().nth(MAX_CHARS) {
            Some((end, _)) => format!("{}\n[It goes on: read the file for the rest.]", &content[..end]),
            None => content,
        }
    }
}

#[cfg(test)]
#[path = "read_project_instructions_service_tests.rs"]
mod tests;
