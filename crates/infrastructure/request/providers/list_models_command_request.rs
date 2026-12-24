/// Input of [`list_models_command`](crate::commands::providers::list_models_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListModelsCommandRequest {
    /// Include models hidden from the picker.
    pub all: bool,
    /// Skip the cache.
    pub refresh: bool,
}
