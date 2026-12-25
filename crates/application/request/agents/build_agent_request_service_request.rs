use cyrano_domain::entities::{Project, Session};
use cyrano_domain::value_objects::ModelRef;

/// What [`BuildAgentRequestService`](crate::services::BuildAgentRequestService) takes.
#[derive(Clone, Copy)]
pub struct BuildAgentRequestServiceRequest<'a> {
    pub session: &'a Session,
    pub project: &'a Project,
    /// The session's worktree, or the project root.
    pub workdir: &'a str,
    pub model: &'a ModelRef,
}
