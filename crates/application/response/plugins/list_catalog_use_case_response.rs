use cyrano_domain::entities::{CatalogEntry, SuggestedSkill};

/// What [`ListCatalogUseCase`](crate::use_cases::plugins::ListCatalogUseCase) gives back.
pub struct ListCatalogUseCaseResponse {
    pub entries: Vec<CatalogEntry>,
    /// Of public repositories, to bring from there.
    pub skills: Vec<SuggestedSkill>,
}
