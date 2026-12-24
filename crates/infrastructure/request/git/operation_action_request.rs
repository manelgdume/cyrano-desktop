use cyrano_domain::value_objects::OperationAction;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum OperationActionRequest {
    /// Go on, with the conflicts resolved and staged.
    Continue,
    /// Put everything back as it was before.
    Abort,
}

impl From<OperationActionRequest> for OperationAction {
    fn from(action: OperationActionRequest) -> Self {
        match action {
            OperationActionRequest::Continue => Self::Continue,
            OperationActionRequest::Abort => Self::Abort,
        }
    }
}
