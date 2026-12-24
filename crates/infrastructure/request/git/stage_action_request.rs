use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum StageActionRequest {
    Stage,
    Unstage,
    Discard,
}
