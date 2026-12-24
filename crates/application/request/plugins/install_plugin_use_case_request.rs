use cyrano_domain::value_objects::PluginSpec;

#[derive(Debug, Clone)]
pub struct InstallPluginUseCaseRequest {
    pub name: String,
    pub description: String,
    pub spec: PluginSpec,
    pub source: Option<String>,
    /// Values of the names in the transport's `secrets`; they go to the keychain.
    pub secrets: Vec<(String, String)>,
}
