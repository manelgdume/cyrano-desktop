use super::*;
use serde_json::{json, Value};

/// The prices of a provider with this model.
fn prices(model: Value) -> Vec<ModelPrice> {
    let provider: ListedProvider = Lenient::read(&json!({"models": {"gpt-5.5": model}}));
    provider.prices("openai").collect()
}

fn rates(input: u64, output: u64, cache_read: u64, cache_write: u64) -> TokenRates {
    TokenRates {
        input,
        output,
        cache_read,
        cache_write,
    }
}

#[test]
fn a_price_has_its_tiers_and_its_fast_mode() {
    let prices = prices(json!({
        "name": "GPT-5.5",
        "cost": {
            "input": 5, "output": 30, "cache_read": 0.5,
            "tiers": [
                {"input": 20, "output": 90, "tier": {"type": "context", "size": 500000}},
                {"input": 10, "output": 45, "cache_read": 1, "tier": {"type": "context", "size": 272000}},
                {"input": 1, "output": 1, "tier": {"type": "moon", "size": 1}},
            ],
        },
        "experimental": {"modes": {"fast": {"cost": {"input": 12.5, "output": 75, "cache_read": 1.25}}}},
    }));

    let tier = |above, rates| PriceTier { above, rates };
    let expected = ModelPrice {
        model: ModelRef::new("openai", "gpt-5.5"),
        rates: rates(5_000_000, 30_000_000, 500_000, 5_000_000),
        tiers: vec![
            tier(272_000, rates(10_000_000, 45_000_000, 1_000_000, 10_000_000)),
            tier(500_000, rates(20_000_000, 90_000_000, 20_000_000, 20_000_000)),
        ],
        fast: Some(rates(12_500_000, 75_000_000, 1_250_000, 12_500_000)),
    };
    assert_eq!(prices, [expected]);
}

#[test]
fn what_is_not_a_price_is_left_out() {
    for model in [
        json!({}),
        json!([]),
        json!({"cost": {"input": 0, "output": 0}}),
        json!({"cost": {"input": -1, "output": 2}}),
        json!({"cost": {"input": 1}}),
        json!({"cost": {"input": "1", "output": 2}}),
    ] {
        assert_eq!(prices(model.clone()), [], "{model}");
    }
}
