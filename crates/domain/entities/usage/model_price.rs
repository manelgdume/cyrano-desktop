use crate::value_objects::{Cost, ModelRef, TokenRates, Usage};
use serde::{Deserialize, Serialize};

/// What a model costs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelPrice {
    pub model: ModelRef,
    pub rates: TokenRates,
    /// Other prices for long prompts, from the shortest to the longest.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tiers: Vec<PriceTier>,
    /// The prices of its fast mode, where they are known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fast: Option<TokenRates>,
}

/// The prices of a whole call once its prompt is longer than `above` tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceTier {
    pub above: u64,
    pub rates: TokenRates,
}

impl ModelPrice {
    /// What a call costs; `None` for a fast one when the price of that is not known.
    pub fn cost_of(&self, usage: &Usage, fast: bool) -> Option<Cost> {
        let rates = if fast {
            self.fast?
        } else {
            self.rates_for(usage.prompt_tokens())
        };
        Some(rates.cost_of(usage))
    }

    fn rates_for(&self, prompt_tokens: u64) -> TokenRates {
        self.tiers
            .iter()
            .rev()
            .find(|tier| prompt_tokens > tier.above)
            .map_or(self.rates, |tier| tier.rates)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rates(input: u64) -> TokenRates {
        TokenRates {
            input,
            output: 0,
            cache_read: input,
            cache_write: input,
        }
    }

    fn price(fast: Option<TokenRates>) -> ModelPrice {
        let tier = |above, input| PriceTier {
            above,
            rates: rates(input),
        };
        ModelPrice {
            model: ModelRef::new("openai", "gpt-5.5"),
            rates: rates(1),
            tiers: vec![tier(100, 2), tier(200, 3)],
            fast,
        }
    }

    #[test]
    fn a_long_prompt_changes_the_price_of_all_of_it() {
        for (prompt, expected) in [(100, 100), (101, 202), (200, 400), (201, 603)] {
            // What came from the cache makes the prompt long too.
            let usage = Usage::from_prompt(prompt, 60, 30, 5);

            let cost = price(None).cost_of(&usage, false);

            assert_eq!(cost, Some(Cost::from_picodollars(expected)), "{prompt}");
        }
    }

    #[test]
    fn a_fast_call_has_its_own_price_or_none() {
        let usage = Usage::from_prompt(300, 0, 0, 0);

        let known = price(Some(rates(10))).cost_of(&usage, true);

        assert_eq!(known, Some(Cost::from_picodollars(3_000)));
        assert_eq!(price(None).cost_of(&usage, true), None);
    }
}
