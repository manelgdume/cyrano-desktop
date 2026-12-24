#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListModelsUseCaseRequest {
    /// Include hidden models (Settings › Local models).
    pub all: bool,
    /// Drop the cached list first.
    pub refresh: bool,
}
