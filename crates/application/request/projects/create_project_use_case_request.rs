/// What [`CreateProjectUseCase`](crate::use_cases::projects::CreateProjectUseCase) takes.
pub struct CreateProjectUseCaseRequest<'a> {
    pub root_path: &'a str,
}
