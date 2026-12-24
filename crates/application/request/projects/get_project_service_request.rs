use cyrano_domain::entities::ProjectId;

/// What [`GetProjectService`](crate::services::GetProjectService) takes.
pub struct GetProjectServiceRequest {
    pub id: ProjectId,
}
