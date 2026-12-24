use cyrano_domain::value_objects::StashScope;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum StashScopeRequest {
    /// Files git knows, staged or not.
    Tracked,
    /// Untracked files too.
    All,
    Staged,
}

impl From<StashScopeRequest> for StashScope {
    fn from(scope: StashScopeRequest) -> Self {
        match scope {
            StashScopeRequest::Tracked => Self::Tracked,
            StashScopeRequest::All => Self::All,
            StashScopeRequest::Staged => Self::Staged,
        }
    }
}
