use crate::request::MatchHookServiceRequest;
use crate::response::MatchHookServiceResponse;

/// Whether a hook plugin is for a tool call.
#[derive(Debug, Default, Clone, Copy)]
pub struct MatchHookService;

impl MatchHookService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, input: MatchHookServiceRequest<'_>) -> MatchHookServiceResponse {
        let MatchHookServiceRequest {
            tools,
            pattern,
            tool,
            target,
        } = input;
        let for_the_tool = tools.is_empty() || tools.iter().any(|name| Self::covers(name.trim(), tool));
        let pattern = pattern.map(str::trim).filter(|pattern| !pattern.is_empty());
        MatchHookServiceResponse {
            matches: for_the_tool && pattern.is_none_or(|pattern| Self::is_in(pattern, target)),
        }
    }

    /// A path is the same with either slash: the model writes both on Windows.
    fn is_in(pattern: &str, target: &str) -> bool {
        let [pattern, target] = [pattern, target].map(|text| text.replace('\\', "/"));
        if pattern.contains('*') {
            Self::covers(&pattern, &target)
        } else {
            target.contains(&pattern)
        }
    }

    /// Whether the pattern is the whole text, `*` being any part of it.
    fn covers(pattern: &str, text: &str) -> bool {
        let Some((start, rest)) = pattern.split_once('*') else {
            return pattern == text;
        };
        let Some(mut left) = text.strip_prefix(start) else {
            return false;
        };
        let (middle, end) = rest.rsplit_once('*').unwrap_or(("", rest));
        for part in middle.split('*') {
            match left.split_once(part) {
                Some((_, after)) => left = after,
                None => return false,
            }
        }
        left.ends_with(end)
    }
}

#[cfg(test)]
#[path = "match_hook_service_tests.rs"]
mod tests;
