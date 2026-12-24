use crate::response::n32;
use cyrano_domain::entities::UsageTotal;

/// What several calls add up to. `dollars` only has the calls whose cost is known, so the others
/// are counted beside it.
#[derive(Debug, Clone, Copy, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UsageTotalResponse {
    /// Never infinite nor `NaN`, so not the `number | null` a float would be.
    #[specta(type = u32)]
    pub dollars: f64,
    /// Everything the models read, `cached_tokens` included.
    pub prompt_tokens: u64,
    /// What came from the provider's cache, which is cheaper.
    pub cached_tokens: u64,
    pub output_tokens: u64,
    pub calls: u32,
    /// Calls to local servers.
    pub free_calls: u32,
    /// Calls to models whose price is not known.
    pub unpriced_calls: u32,
    /// Replies cut before the provider said what they used.
    pub unmeasured_calls: u32,
}

impl From<UsageTotal> for UsageTotalResponse {
    fn from(total: UsageTotal) -> Self {
        Self {
            dollars: total.cost.dollars(),
            prompt_tokens: total.usage.prompt_tokens(),
            cached_tokens: total.usage.cache_read_tokens,
            output_tokens: total.usage.output_tokens,
            calls: n32(total.calls),
            free_calls: n32(total.free_calls),
            unpriced_calls: n32(total.unpriced_calls),
            unmeasured_calls: n32(total.unmeasured_calls),
        }
    }
}
