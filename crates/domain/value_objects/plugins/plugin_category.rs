/// The group a suggested plugin is shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginCategory {
    Code,
    Planning,
    Services,
    Databases,
    WebSearch,
    Documentation,
    Design,
    Workflow,
}
