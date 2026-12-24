use crate::response::CommitResponse;
use cyrano_application::response::GetGraphUseCaseResponse;

/// Output of [`get_graph_command`](crate::commands::git::get_graph_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetGraphCommandResponse {
    pub commits: Vec<CommitResponse>,
}

impl From<GetGraphUseCaseResponse> for GetGraphCommandResponse {
    fn from(response: GetGraphUseCaseResponse) -> Self {
        Self {
            commits: response.commits.into_iter().map(Into::into).collect(),
        }
    }
}
