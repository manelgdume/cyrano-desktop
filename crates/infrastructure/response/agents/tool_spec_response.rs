use cyrano_application::request::GetToolKindServiceRequest;
use cyrano_application::services::GetToolKindService;
use cyrano_domain::entities::ToolSpec;
use serde::Serialize;
use serde_json::Value;

/// A tool as the model sees it.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolSpecResponse {
    pub name: String,
    pub description: String,
    /// read, list, search, edit, write, bash, mcp, plan
    pub kind: String,
    pub input_schema: Value,
}

impl From<ToolSpec> for ToolSpecResponse {
    fn from(spec: ToolSpec) -> Self {
        let kind = GetToolKindService::new()
            .execute(GetToolKindServiceRequest { name: &spec.name })
            .kind;
        Self {
            kind: kind.as_str().into(),
            name: spec.name,
            description: spec.description,
            input_schema: spec.input_schema,
        }
    }
}
