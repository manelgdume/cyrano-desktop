/// What [`SearchRegistryUseCase`](crate::use_cases::plugins::SearchRegistryUseCase) takes.
#[derive(Debug, Clone)]
pub struct SearchRegistryUseCaseRequest {
    /// Part of the name to look for.
    pub search: String,
    /// Where the previous page ended.
    pub cursor: Option<String>,
}
