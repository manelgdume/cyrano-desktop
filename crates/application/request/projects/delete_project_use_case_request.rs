use cyrano_domain::entities::ProjectId;

/// What [`DeleteProjectUseCase`](crate::use_cases::projects::DeleteProjectUseCase) takes.
pub struct DeleteProjectUseCaseRequest {
    pub id: ProjectId,
}
