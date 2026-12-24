use cyrano_domain::entities::Project;

/// What [`GetProjectService`](crate::services::GetProjectService) gives back.
pub struct GetProjectServiceResponse {
    pub project: Project,
}
