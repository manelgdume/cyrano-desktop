use cyrano_domain::entities::{ProviderConfig, SessionId};
use cyrano_domain::value_objects::{ModelRef, RequestUsage};

/// What [`RecordUsageService`](crate::services::RecordUsageService) takes.
pub struct RecordUsageServiceRequest<'a> {
    /// The session the user sees.
    pub session_id: SessionId,
    pub config: &'a ProviderConfig,
    /// The model that was asked.
    pub model: &'a ModelRef,
    pub usage: RequestUsage,
}
