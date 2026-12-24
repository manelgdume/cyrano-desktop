use crate::request::StashScopeRequest;
use cyrano_domain::value_objects::StashAction;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StashActionRequest {
    /// Set changes aside; without a message git describes them.
    Save {
        message: Option<String>,
        scope: StashScopeRequest,
    },
    /// Bring a stash's changes back and keep it.
    Apply { id: String },
    /// Bring a stash's changes back and forget it.
    Pop { id: String },
    /// Forget a stash without bringing it back.
    Drop { id: String },
    /// Forget every stash.
    Clear,
}

impl From<StashActionRequest> for StashAction {
    fn from(action: StashActionRequest) -> Self {
        match action {
            StashActionRequest::Save { message, scope } => Self::Save {
                message,
                scope: scope.into(),
            },
            StashActionRequest::Apply { id } => Self::Apply { id },
            StashActionRequest::Pop { id } => Self::Pop { id },
            StashActionRequest::Drop { id } => Self::Drop { id },
            StashActionRequest::Clear => Self::Clear,
        }
    }
}
