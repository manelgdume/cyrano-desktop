//! What each model lets the user tune: reasoning level, speed tier and context compaction.
//! Taken from each provider's docs (December 2026); unknown models get nothing to tune.

use crate::entities::ProviderSpec;
use crate::request::GetModelOptionsServiceRequest;
use crate::response::GetModelOptionsServiceResponse;
use crate::value_objects::{Effort, ModelFamily, ModelOptions};

#[derive(Debug, Default, Clone, Copy)]
pub struct GetModelOptionsService;

impl GetModelOptionsService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, request: GetModelOptionsServiceRequest<'_>) -> GetModelOptionsServiceResponse {
        let GetModelOptionsServiceRequest { model } = request;
        let id = model.model_id.to_ascii_lowercase();
        let options = match ProviderSpec::family_of(&model.provider) {
            ModelFamily::Claude => Self::claude(Self::base_id(&id)),
            ModelFamily::Gpt => Self::openai(&id),
            ModelFamily::Gemini => Self::gemini(id.trim_start_matches("models/")),
            ModelFamily::Grok => Self::grok(&id),
            // `reasoning_effort` none/low/high/max on every current model; thinking is on
            // by default and `none` turns it off.
            ModelFamily::DeepSeek => ModelOptions {
                efforts: vec![Effort::Off, Effort::Low, Effort::High, Effort::Max],
                ..ModelOptions::default()
            },
            // OpenRouter is left alone: its reasoning settings are not sent.
            ModelFamily::Routed => ModelOptions::default(),
            // Ollama's OpenAI endpoint maps `reasoning_effort` for GPT-OSS; other local
            // models think or don't, with nothing to choose.
            ModelFamily::Open if id.contains("gpt-oss") => ModelOptions {
                efforts: vec![Effort::Low, Effort::Medium, Effort::High],
                ..ModelOptions::default()
            },
            ModelFamily::Open => ModelOptions::default(),
        };
        GetModelOptionsServiceResponse { options }
    }

    /// Without a `-YYYYMMDD` snapshot suffix.
    fn base_id(model: &str) -> &str {
        match model.rsplit_once('-') {
            Some((base, date)) if date.len() == 8 && date.bytes().all(|b| b.is_ascii_digit()) => base,
            _ => model,
        }
    }

    /// Compaction thresholds offered for a window of `window` tokens.
    fn thresholds(window: u64) -> Vec<u64> {
        if window >= 500_000 {
            vec![100_000, 200_000, 400_000, 800_000]
        } else {
            vec![100_000, 150_000]
        }
    }

    /// Claude: `output_config.effort` from 4.6 (`xhigh` from 4.7); thinking can be turned off
    /// everywhere but Fable, Mythos and Opus 5.5; fast mode on Opus 5.5, Fable 5.2 and Mythos
    /// 5.2; threshold compaction on 4.6 and later and on Haiku 4.5.
    fn claude(id: &str) -> ModelOptions {
        let known = id.starts_with("claude-");
        let legacy = id.contains("-3-")
            || id.contains("-3.")
            || id.ends_with("-4")
            || ["-4-0", "-4-1", "-4-5"]
                .iter()
                .any(|version| id.contains(version));
        let haiku_4_5 = id.starts_with("claude-haiku-4-5");
        let efforts = if !known || legacy {
            Vec::new()
        } else {
            let no_off =
                id.starts_with("claude-fable") || id.starts_with("claude-mythos") || id == "claude-opus-5-5";
            let no_xhigh = id.contains("-4-6") || id.contains("mythos-preview");
            let mut levels = vec![Effort::Low, Effort::Medium, Effort::High];
            if !no_xhigh {
                levels.push(Effort::XHigh);
            }
            levels.push(Effort::Max);
            if !no_off {
                levels.insert(0, Effort::Off);
            }
            levels
        };
        ModelOptions {
            efforts,
            fast: ["claude-opus-5-5", "claude-fable-5-2", "claude-mythos-5-2"].contains(&id),
            compaction: if haiku_4_5 {
                Self::thresholds(200_000)
            } else if known && !legacy && !id.contains("mythos-preview") {
                Self::thresholds(1_000_000)
            } else {
                Vec::new()
            },
        }
    }

    /// xAI (docs.grok.com, reasoning guide): `reasoning_effort` on Grok 4.3 (`none` to `high`,
    /// the only one that turns reasoning off), 4.5 (`low` to `high`) and 4.6 onwards (also
    /// `xhigh`). Other Grok models reason without a setting.
    fn grok(id: &str) -> ModelOptions {
        let version = id
            .strip_prefix("grok-4.")
            .and_then(|rest| rest.split(|c: char| !c.is_ascii_digit()).next())
            .and_then(|minor| minor.parse::<u32>().ok());
        let efforts = match version {
            Some(3) => vec![Effort::Off, Effort::Low, Effort::Medium, Effort::High],
            Some(5) => vec![Effort::Low, Effort::Medium, Effort::High],
            Some(minor) if (6..20).contains(&minor) => {
                vec![Effort::Low, Effort::Medium, Effort::High, Effort::XHigh]
            }
            _ => Vec::new(),
        };
        ModelOptions {
            efforts,
            ..ModelOptions::default()
        }
    }

    /// OpenAI (Responses API). GPT-6: `low`–`max`, plus `none` on Terra and Luna, Fast tier,
    /// compaction. GPT-5.4 and later: `none`–`xhigh`. Older reasoning models: `low`–`high`.
    fn openai(id: &str) -> ModelOptions {
        let chat_only = id.contains("-chat") || id.contains("audio") || id.contains("realtime");
        // `-pro` variants have their own rules, which the docs read don't list: offer nothing.
        if chat_only || id.contains("-pro") {
            return ModelOptions::default();
        }
        match Self::gpt_version(id) {
            Some((6.., _)) => Self::gpt_6(id),
            Some((5, minor)) if minor >= 4 => Self::gpt_5_4(minor),
            Some((5, _)) => Self::low_to_high(),
            _ if id.contains("codex") || Self::is_o_series(id) => Self::low_to_high(),
            _ => ModelOptions::default(),
        }
    }

    /// Major and minor version of a `gpt-…` model.
    fn gpt_version(id: &str) -> Option<(u32, u32)> {
        let rest = id.strip_prefix("gpt-")?;
        let mut parts = rest.split(|c: char| !c.is_ascii_digit());
        let major = parts.next()?.parse::<u32>().ok()?;
        let minor = if rest[major.to_string().len()..].starts_with('.') {
            parts
                .next()
                .and_then(|part| part.parse::<u32>().ok())
                .unwrap_or(0)
        } else {
            0
        };
        Some((major, minor))
    }

    /// `o3`, `o4-mini`…
    fn is_o_series(id: &str) -> bool {
        id.starts_with('o') && id.chars().nth(1).is_some_and(|c| c.is_ascii_digit())
    }

    /// GPT-6 and later.
    fn gpt_6(id: &str) -> ModelOptions {
        let mut efforts = vec![
            Effort::Low,
            Effort::Medium,
            Effort::High,
            Effort::XHigh,
            Effort::Max,
        ];
        if id.contains("terra") || id.contains("luna") {
            efforts.insert(0, Effort::Off);
        }
        ModelOptions {
            efforts,
            fast: true,
            compaction: Self::thresholds(1_050_000),
        }
    }

    /// GPT-5.4 and later; compaction from 5.5.
    fn gpt_5_4(minor: u32) -> ModelOptions {
        ModelOptions {
            efforts: vec![
                Effort::Off,
                Effort::Low,
                Effort::Medium,
                Effort::High,
                Effort::XHigh,
            ],
            fast: false,
            compaction: if minor >= 5 {
                Self::thresholds(1_050_000)
            } else {
                Vec::new()
            },
        }
    }

    fn low_to_high() -> ModelOptions {
        ModelOptions {
            efforts: vec![Effort::Low, Effort::Medium, Effort::High],
            ..ModelOptions::default()
        }
    }

    /// Gemini: `thinkingLevel` per model on 3 and later (reasoning can't be turned off there);
    /// a thinking budget on 2.5, where Flash and Flash-Lite can turn it off.
    fn gemini(id: &str) -> ModelOptions {
        let efforts = if id.starts_with("gemini-helium") {
            vec![
                Effort::Minimal,
                Effort::Low,
                Effort::Medium,
                Effort::High,
                Effort::XHigh,
            ]
        } else if id.starts_with("gemini-4-carbon") {
            vec![Effort::Low, Effort::Medium, Effort::High]
        } else if id.starts_with("gemini-4") {
            vec![Effort::Low, Effort::Medium, Effort::High, Effort::XHigh]
        } else if id.starts_with("gemini-3.8-flash") || id.contains("-pro") && id.starts_with("gemini-3") {
            vec![Effort::Low, Effort::Medium, Effort::High]
        } else if id.starts_with("gemini-3") {
            vec![Effort::Minimal, Effort::Low, Effort::Medium, Effort::High]
        } else if id.starts_with("gemini-2.5-pro") {
            vec![Effort::Low, Effort::Medium, Effort::High]
        } else if id.starts_with("gemini-2.5") {
            vec![Effort::Off, Effort::Low, Effort::Medium, Effort::High]
        } else if id.starts_with("gemini-") && !id.starts_with("gemini-1") && !id.starts_with("gemini-2") {
            // A newer family not listed yet: the levels every Gemini 3+ model shares.
            vec![Effort::Low, Effort::Medium, Effort::High]
        } else {
            Vec::new()
        };
        ModelOptions {
            efforts,
            ..ModelOptions::default()
        }
    }
}

#[cfg(test)]
#[path = "get_model_options_service_tests.rs"]
mod tests;
