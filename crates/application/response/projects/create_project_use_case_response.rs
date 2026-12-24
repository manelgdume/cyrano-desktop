use cyrano_domain::entities::Project;

/// What [`CreateProjectUseCase`](crate::use_cases::projects::CreateProjectUseCase) gives back.
pub struct CreateProjectUseCaseResponse {
    pub project: Project,
}
