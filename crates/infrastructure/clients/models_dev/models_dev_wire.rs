//! What models.dev says, as JSON: only the fields the app uses.

use cyrano_domain::entities::{ModelPrice, PriceTier};
use cyrano_domain::value_objects::{ModelRef, TokenRates};
use cyrano_shared::json::{Lenient, LenientList};
use serde::Deserialize;
use std::collections::BTreeMap;

/// The providers, by id. One that makes no sense reads as one without models.
pub(crate) type PriceIndex = BTreeMap<String, Lenient<ListedProvider>>;

#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct ListedProvider {
    /// By model id.
    models: Lenient<BTreeMap<String, Lenient<ListedModel>>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct ListedModel {
    cost: Lenient<ListedCost>,
    experimental: Lenient<Experimental>,
}

/// In US dollars per million tokens.
#[derive(Default, Deserialize)]
#[serde(default)]
struct ListedCost {
    input: Lenient<Option<f64>>,
    output: Lenient<Option<f64>>,
    cache_read: Lenient<Option<f64>>,
    cache_write: Lenient<Option<f64>>,
    tiers: LenientList<ListedTier>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct ListedTier {
    #[serde(flatten)]
    cost: Lenient<ListedCost>,
    tier: Lenient<TierLimit>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct TierLimit {
    #[serde(rename = "type")]
    kind: Lenient<String>,
    size: Lenient<u64>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Experimental {
    modes: Lenient<Modes>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Modes {
    fast: Lenient<Mode>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Mode {
    cost: Lenient<ListedCost>,
}

impl ListedProvider {
    /// The models whose price is listed.
    pub(crate) fn prices<'a>(&'a self, provider: &'a str) -> impl Iterator<Item = ModelPrice> + 'a {
        self.models
            .iter()
            .filter_map(move |(id, model)| model.price(ModelRef::new(provider, id)))
    }
}

impl ListedModel {
    fn price(&self, model: ModelRef) -> Option<ModelPrice> {
        let rates = self.cost.rates()?;
        let mut tiers: Vec<PriceTier> = self.cost.tiers.iter().filter_map(ListedTier::price).collect();
        tiers.sort_by_key(|tier| tier.above);
        Some(ModelPrice {
            model,
            rates,
            tiers,
            fast: self.experimental.modes.fast.cost.rates(),
        })
    }
}

impl ListedTier {
    fn price(&self) -> Option<PriceTier> {
        let above = *self.tier.size;
        (*self.tier.kind == "context" && above > 0).then_some(PriceTier {
            above,
            rates: self.cost.rates()?,
        })
    }
}

impl ListedCost {
    /// A dollar per million tokens, in picodollars per token.
    const PICODOLLARS: f64 = 1e6;

    /// `None` when it is not a price. Zero is not one either: it is what the list says of the
    /// models whose price depends on something else.
    fn rates(&self) -> Option<TokenRates> {
        let input = Self::rate(*self.input)?;
        let output = Self::rate(*self.output)?;
        (input + output > 0).then(|| TokenRates {
            input,
            output,
            // Where there is no price for the cache, its tokens are plain input.
            cache_read: Self::rate(*self.cache_read).unwrap_or(input),
            cache_write: Self::rate(*self.cache_write).unwrap_or(input),
        })
    }

    fn rate(dollars: Option<f64>) -> Option<u64> {
        dollars
            .filter(|dollars| dollars.is_finite() && *dollars >= 0.0)
            .map(|dollars| (dollars * Self::PICODOLLARS).round() as u64)
    }
}

#[cfg(test)]
#[path = "models_dev_wire_tests.rs"]
mod tests;
