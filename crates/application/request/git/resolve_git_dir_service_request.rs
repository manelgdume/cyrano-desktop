use crate::request::GitTarget;

/// What [`ResolveGitDirService`](crate::services::ResolveGitDirService) takes.
pub struct ResolveGitDirServiceRequest {
    pub target: GitTarget,
}
