use serde::{Deserialize, Serialize};
use std::fmt;

/// Colour theme of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Dark,
    Light,
    /// Follows the OS.
    System,
}

impl Theme {
    /// Every value, in declaration order.
    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];

    /// Text it is stored and sent as.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == text)
    }
}

impl fmt::Display for Theme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Settings are stored as JSON.
    #[test]
    fn stored_themes_are_read_back() {
        for (theme, stored) in [
            (Theme::Dark, "\"dark\""),
            (Theme::Light, "\"light\""),
            (Theme::System, "\"system\""),
        ] {
            assert_eq!(serde_json::to_string(&theme).unwrap(), stored);
            assert_eq!(serde_json::from_str::<Theme>(stored).unwrap(), theme, "{stored}");
        }
    }
}
