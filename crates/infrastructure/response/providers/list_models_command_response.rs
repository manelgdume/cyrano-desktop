use crate::response::ModelResponse;
use cyrano_application::response::ListModelsUseCaseResponse;

/// Output of [`list_models_command`](crate::commands::providers::list_models_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListModelsCommandResponse {
    pub models: Vec<ModelResponse>,
}

impl From<ListModelsUseCaseResponse> for ListModelsCommandResponse {
    fn from(response: ListModelsUseCaseResponse) -> Self {
        Self {
            models: response.models.into_iter().map(Into::into).collect(),
        }
    }
}
