use crate::entities::BilledCall;

/// What is known of what one request to a provider used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestUsage {
    /// The calls the provider bills for it: usually one, none for some declined replies, and
    /// several when it compacted the context or another model took over.
    Measured(Vec<BilledCall>),
    /// The reply was cut before the provider said.
    Unmeasured,
}
