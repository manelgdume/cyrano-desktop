/// What an OpenAI, xAI or DeepSeek model is, told by its id: their Models APIs give nothing else.
pub(super) struct OpenAiModel;

impl OpenAiModel {
    /// Reasoning models take `reasoning`; older chat models reject it.
    pub(super) fn is_reasoning(model: &str) -> bool {
        let id = model.to_ascii_lowercase();
        if id.contains("-chat") {
            return false;
        }
        if id.starts_with('o') && id.chars().nth(1).is_some_and(|c| c.is_ascii_digit()) {
            return true;
        }
        if id.contains("codex") {
            return true;
        }
        id.strip_prefix("gpt-")
            .and_then(|rest| rest.split(|c: char| !c.is_ascii_digit()).next())
            .and_then(|major| major.parse::<u32>().ok())
            .is_some_and(|major| major >= 5)
    }

    /// Context windows from the model pages: GPT-6 and GPT-5.5 take 1.05M tokens, GPT-5.4
    /// mini 400K; Grok 4.5 to 4.7 500K, Grok 4.3 and 4.20 1M; others fall back to 128K.
    pub(super) fn known_window(id: &str) -> u64 {
        if ["grok-4.5", "grok-4.6", "grok-4.7"]
            .iter()
            .any(|prefix| id.starts_with(prefix))
        {
            500_000
        } else if id.starts_with("grok-4.3") || id.starts_with("grok-4.20") {
            1_000_000
        } else if id.starts_with("gpt-6") || id.starts_with("gpt-5.5") || id.starts_with("gpt-5.6") {
            1_050_000
        } else if id.starts_with("gpt-5.4") {
            400_000
        } else {
            128_000
        }
    }

    /// The name people know a model by: "GPT-5.4 Mini" for `gpt-5.4-mini`. The o-series and what
    /// isn't known go by their id.
    pub(super) fn name(id: &str) -> String {
        let Some((family, rest)) = id.split_once('-') else {
            return id.to_string();
        };
        let mut name = match family {
            "gpt" => "GPT".to_string(),
            "grok" => "Grok".to_string(),
            "deepseek" => "DeepSeek".to_string(),
            "codex" => "Codex".to_string(),
            _ => return id.to_string(),
        };
        let is_number = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit());
        let mut previous = "";
        for part in rest.split('-') {
            let separator = if previous.is_empty() && family == "gpt" {
                '-'
            } else if is_number(previous) && is_number(part) {
                // `grok-4-1` is Grok 4.1, and `2026-04-23` a date.
                if previous.len() == 1 && part.len() == 1 {
                    '.'
                } else if part.len() == 2 {
                    '-'
                } else {
                    ' '
                }
            } else {
                ' '
            };
            name.push(separator);
            let mut letters = part.chars();
            name.extend(letters.next().map(|first| first.to_ascii_uppercase()));
            name.push_str(letters.as_str());
            previous = part;
        }
        name
    }
}

#[cfg(test)]
#[path = "openai_model_tests.rs"]
mod tests;
