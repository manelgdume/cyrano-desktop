//! The pattern an "Always allow" stores for a tool call.

use crate::request::SuggestPatternServiceRequest;
use crate::response::SuggestPatternServiceResponse;
use crate::value_objects::ToolKind;

#[derive(Debug, Default, Clone, Copy)]
pub struct SuggestPatternService;

impl SuggestPatternService {
    pub fn new() -> Self {
        Self
    }

    /// The program and its subcommand (`cargo test`, `pnpm run`), or just the program when the
    /// next word is a flag or a path. `None` for tools other than `bash`.
    pub fn execute(&self, input: SuggestPatternServiceRequest<'_>) -> SuggestPatternServiceResponse {
        let SuggestPatternServiceRequest { kind, subject } = input;
        let pattern = if kind == ToolKind::Bash {
            Self::pattern(subject)
        } else {
            None
        };
        SuggestPatternServiceResponse { pattern }
    }

    /// The program, plus its subcommand when it has one (`cargo test`, `git push`).
    fn pattern(subject: &str) -> Option<String> {
        let mut words = subject.split_whitespace();
        let program = words.next()?;
        match words.next() {
            Some(subcommand)
                if subcommand
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ':')
                    && !subcommand.starts_with('-') =>
            {
                Some(format!("{program} {subcommand}"))
            }
            _ => Some(program.to_string()),
        }
    }
}

#[cfg(test)]
#[path = "suggest_pattern_service_tests.rs"]
mod tests;
