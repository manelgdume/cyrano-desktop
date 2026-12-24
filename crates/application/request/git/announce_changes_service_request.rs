use crate::request::GitTarget;

/// What [`AnnounceChangesService`](crate::services::AnnounceChangesService) takes.
pub struct AnnounceChangesServiceRequest {
    pub target: GitTarget,
}
