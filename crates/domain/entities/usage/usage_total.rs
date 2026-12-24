use crate::value_objects::{Cost, Usage};
use std::iter::Sum;
use std::ops::Add;

/// What several calls add up to. `cost` only has the calls whose cost is known, so the others
/// are counted beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UsageTotal {
    pub cost: Cost,
    pub usage: Usage,
    pub calls: u64,
    /// Calls to local servers.
    pub free_calls: u64,
    pub unpriced_calls: u64,
    pub unmeasured_calls: u64,
}

impl Add for UsageTotal {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            cost: self.cost + other.cost,
            usage: Usage {
                input_tokens: self.usage.input_tokens + other.usage.input_tokens,
                output_tokens: self.usage.output_tokens + other.usage.output_tokens,
                cache_read_tokens: self.usage.cache_read_tokens + other.usage.cache_read_tokens,
                cache_write_tokens: self.usage.cache_write_tokens + other.usage.cache_write_tokens,
            },
            calls: self.calls + other.calls,
            free_calls: self.free_calls + other.free_calls,
            unpriced_calls: self.unpriced_calls + other.unpriced_calls,
            unmeasured_calls: self.unmeasured_calls + other.unmeasured_calls,
        }
    }
}

impl Sum for UsageTotal {
    fn sum<I: Iterator<Item = Self>>(totals: I) -> Self {
        totals.fold(Self::default(), Add::add)
    }
}
