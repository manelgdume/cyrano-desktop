use crate::entities::UsageTotal;
use crate::value_objects::ModelRef;

/// What a model has used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelUsage {
    pub model: ModelRef,
    pub total: UsageTotal,
}
