use cyrano_domain::value_objects::Theme;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum ThemeRequest {
    Dark,
    Light,
    System,
}

impl From<ThemeRequest> for Theme {
    fn from(theme: ThemeRequest) -> Self {
        match theme {
            ThemeRequest::Dark => Self::Dark,
            ThemeRequest::Light => Self::Light,
            ThemeRequest::System => Self::System,
        }
    }
}
