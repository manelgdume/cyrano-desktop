use crate::value_objects::{Cost, Usage};
use serde::{Deserialize, Serialize};

/// What each kind of token costs, in picodollars. A dollar per million tokens, which is how
/// providers say it, is a million picodollars per token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenRates {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
}

impl TokenRates {
    pub fn cost_of(&self, usage: &Usage) -> Cost {
        let picodollars = [
            (usage.input_tokens, self.input),
            (usage.output_tokens, self.output),
            (usage.cache_read_tokens, self.cache_read),
            (usage.cache_write_tokens, self.cache_write),
        ]
        .into_iter()
        .map(|(tokens, rate)| tokens.saturating_mul(rate))
        .fold(0, u64::saturating_add);
        Cost::from_picodollars(picodollars)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_of_token_has_its_price() {
        let rates = TokenRates {
            input: 5_000_000,
            output: 25_000_000,
            cache_read: 500_000,
            cache_write: 6_250_000,
        };
        let usage = Usage {
            input_tokens: 1_000,
            output_tokens: 2_000,
            cache_read_tokens: 100_000,
            cache_write_tokens: 4_000,
        };

        let cost = rates.cost_of(&usage);

        // 0.005 + 0.05 + 0.05 + 0.025
        assert_eq!(cost.dollars(), 0.13);
    }
}
