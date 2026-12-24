use crate::request::ReadSkillTextServiceRequest;
use crate::response::ReadSkillTextServiceResponse;

/// Reads a `SKILL.md`: its name and when to use it, between `---` lines, and then the
/// instructions. It is not strict YAML: many people write a `:` without quotes, which that refuses.
#[derive(Debug, Default, Clone, Copy)]
pub struct ReadSkillTextService;

impl ReadSkillTextService {
    /// How much of the instructions stands for a description that is missing.
    const SUMMARY: usize = 200;

    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, input: ReadSkillTextServiceRequest<'_>) -> ReadSkillTextServiceResponse {
        let text = input.text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
        let (header, content) = Self::split(&text);
        let name = Self::field(header, "name").unwrap_or_else(|| input.folder.into());
        let description = Self::field(header, "description").unwrap_or_else(|| Self::summary(content));
        ReadSkillTextServiceResponse {
            name: name.chars().take(60).collect(),
            description,
            content: content.trim().into(),
        }
    }

    fn split(text: &str) -> (&str, &str) {
        text.strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---"))
            .unwrap_or(("", text))
    }

    /// The value of a field, on one line whatever way it was written.
    fn field(header: &str, name: &str) -> Option<String> {
        let mut lines = header.lines();
        let first = lines.find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))?;
        let first = first.trim();
        // `>` and `|` say that the text is in the lines below.
        let first = if first.starts_with(['>', '|']) { "" } else { first };
        let below = lines
            .take_while(|line| line.is_empty() || line.starts_with([' ', '\t']))
            .map(str::trim);
        let words: Vec<&str> = std::iter::once(first)
            .chain(below)
            .filter(|line| !line.is_empty())
            .collect();
        let value = Self::without_quotes(&words.join(" "));
        (!value.is_empty()).then_some(value)
    }

    fn without_quotes(value: &str) -> String {
        let inside = |quote: char| value.strip_prefix(quote)?.strip_suffix(quote);
        if let Some(text) = inside('"') {
            return text.replace("\\\"", "\"").replace("\\n", " ");
        }
        inside('\'').map_or_else(|| value.into(), |text| text.replace("''", "'"))
    }

    /// The first line that says something.
    fn summary(content: &str) -> String {
        content
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty() && !line.starts_with('#'))
            .unwrap_or_default()
            .chars()
            .take(Self::SUMMARY)
            .collect()
    }
}

#[cfg(test)]
#[path = "read_skill_text_service_tests.rs"]
mod tests;
