use cyrano_domain::value_objects::PluginCategory;
use serde::Serialize;

/// The group a suggested plugin is shown in.
#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum PluginCategoryResponse {
    Code,
    Planning,
    Services,
    Databases,
    WebSearch,
    Documentation,
    Design,
    Workflow,
}

impl From<PluginCategory> for PluginCategoryResponse {
    fn from(value: PluginCategory) -> Self {
        match value {
            PluginCategory::Code => Self::Code,
            PluginCategory::Planning => Self::Planning,
            PluginCategory::Services => Self::Services,
            PluginCategory::Databases => Self::Databases,
            PluginCategory::WebSearch => Self::WebSearch,
            PluginCategory::Documentation => Self::Documentation,
            PluginCategory::Design => Self::Design,
            PluginCategory::Workflow => Self::Workflow,
        }
    }
}
