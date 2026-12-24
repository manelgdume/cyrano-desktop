use cyrano_domain::entities::{ModelUsage, SessionUsage, UsageTotal};

/// What [`GetUsageUseCase`](crate::use_cases::usage::GetUsageUseCase) returns. Every list starts
/// with the most expensive.
#[derive(Debug, Clone, PartialEq)]
pub struct GetUsageUseCaseResponse {
    pub total: UsageTotal,
    pub providers: Vec<ProviderUsage>,
    pub sessions: Vec<SessionUsage>,
}

/// What the models of a provider have used.
#[derive(Debug, Clone, PartialEq)]
pub struct ProviderUsage {
    pub id: String,
    /// Its name, or its id when it is no longer there.
    pub label: String,
    pub total: UsageTotal,
    pub models: Vec<ModelUsage>,
}
