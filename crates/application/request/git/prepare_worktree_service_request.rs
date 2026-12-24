use cyrano_domain::entities::Project;
use cyrano_domain::entities::Session;

#[derive(Debug, Clone)]
pub struct PrepareWorktreeServiceRequest<'a> {
    pub session: Session,
    pub project: &'a Project,
    /// Commit a new branch starts from (a fork's checkpoint); `None` starts it from the
    /// session's base branch, or from HEAD without one.
    pub start: Option<&'a str>,
}
