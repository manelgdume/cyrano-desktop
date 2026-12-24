use serde::{Deserialize, Serialize};
use std::fmt;

/// How hard the model thinks. Maps to each provider's own knob (Anthropic `effort`,
/// OpenAI `reasoning_effort`, Gemini thinking level). [`Effort::ALL`] lists every level, lowest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effort {
    /// No reasoning: OpenAI `none`, Anthropic thinking `disabled` / `between_tools`,
    /// Gemini 2.5 budget 0.
    Off,
    /// OpenAI and Gemini `minimal`.
    Minimal,
    Low,
    Medium,
    #[default]
    High,
    #[serde(rename = "xhigh")]
    XHigh,
    Max,
}

impl Effort {
    /// Every value, in declaration order.
    pub const ALL: [Self; 7] = [
        Self::Off,
        Self::Minimal,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::XHigh,
        Self::Max,
    ];

    /// Text it is stored and sent as.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Minimal => "minimal",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::XHigh => "xhigh",
            Self::Max => "max",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == text)
    }

    /// The five levels every reasoning provider shares.
    pub const SHARED: [Effort; 5] = [Self::Low, Self::Medium, Self::High, Self::XHigh, Self::Max];

    /// Position in [`Effort::ALL`]: higher thinks harder.
    pub fn rank(self) -> usize {
        Self::ALL.iter().position(|effort| *effort == self).unwrap_or(0)
    }
}

impl fmt::Display for Effort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sessions store it as text and settings as JSON, with the same names.
    #[test]
    fn stored_levels_are_read_back() {
        for (effort, stored) in [
            (Effort::Off, "off"),
            (Effort::Minimal, "minimal"),
            (Effort::Low, "low"),
            (Effort::Medium, "medium"),
            (Effort::High, "high"),
            (Effort::XHigh, "xhigh"),
            (Effort::Max, "max"),
        ] {
            assert_eq!(effort.as_str(), stored);
            assert_eq!(Effort::parse(stored), Some(effort), "{stored}");
            assert_eq!(serde_json::to_value(effort).unwrap(), stored);
            assert_eq!(
                serde_json::from_value::<Effort>(stored.into()).unwrap(),
                effort,
                "{stored}"
            );
        }
        assert_eq!(Effort::parse("extreme"), None);
    }
}
