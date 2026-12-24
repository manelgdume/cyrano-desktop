use crate::entities::ModelInfo;
use time::OffsetDateTime;

/// Every model of every usable provider, and when the list was fetched.
#[derive(Debug, Clone, PartialEq)]
pub struct CachedModels {
    pub fetched_at: OffsetDateTime,
    pub models: Vec<ModelInfo>,
}
