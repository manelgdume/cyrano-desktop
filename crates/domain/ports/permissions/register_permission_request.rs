use crate::entities::PermissionRequest;

/// Shows a PermissionCard: the request waits for the user's answer.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait RegisterPermissionRequest: Send + Sync {
    fn execute(&self, request: PermissionRequest);
}
