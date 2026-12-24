use cyrano_domain::entities::{Message, Project, Session};

/// What [`ListRewindFilesService`](crate::services::ListRewindFilesService) takes.
pub struct ListRewindFilesServiceRequest<'a> {
    pub session: &'a Session,
    pub project: &'a Project,
    /// The prompt to go back to and everything after it.
    pub dropped: &'a [Message],
}
