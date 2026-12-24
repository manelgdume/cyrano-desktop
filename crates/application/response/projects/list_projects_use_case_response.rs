use cyrano_domain::entities::Project;

/// What [`ListProjectsUseCase`](crate::use_cases::projects::ListProjectsUseCase) gives back.
pub struct ListProjectsUseCaseResponse {
    pub projects: Vec<Project>,
}
