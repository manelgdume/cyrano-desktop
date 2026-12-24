use cyrano_domain::entities::Project;
use cyrano_domain::entities::Session;

#[derive(Debug, Clone, Copy)]
pub struct RemoveWorktreeServiceRequest<'a> {
    pub session: &'a Session,
    pub project: &'a Project,
    /// Removes it even with uncommitted work.
    pub force: bool,
}
