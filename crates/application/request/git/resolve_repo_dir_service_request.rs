use crate::request::GitTarget;

/// What [`ResolveRepoDirService`](crate::services::ResolveRepoDirService) takes.
pub struct ResolveRepoDirServiceRequest {
    pub target: GitTarget,
}
