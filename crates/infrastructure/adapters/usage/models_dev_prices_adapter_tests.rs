use super::*;
use crate::clients::TestServer;
use cyrano_domain::value_objects::ModelRef;
use std::path::Path;

fn adapter(url: &str) -> ModelsDevPricesAdapter {
    ModelsDevPricesAdapter::new(ModelsDevPricesAdapterDeps {
        models_dev: Arc::new(ModelsDevClient::new(url)),
    })
}

#[tokio::test]
async fn only_the_providers_of_the_catalog_are_kept() {
    let server = TestServer::start(|_| {
        let model = serde_json::json!({"cost": {"input": 1, "output": 2}});
        let list = serde_json::json!({
            "somebody-else": {"models": {"m": model}},
            "openai": {"models": {"gpt-5.5": model, "no-price": {}}},
        });
        (200, list.to_string())
    })
    .await;

    let prices = FetchModelPrices::execute(&adapter(&server.url)).await.unwrap();

    let models: Vec<ModelRef> = prices.into_iter().map(|price| price.model).collect();
    assert_eq!(models, [ModelRef::new("openai", "gpt-5.5")]);
}

/// It would leave every model without a price until the next day.
#[tokio::test]
async fn a_list_without_prices_is_an_error() {
    let server = TestServer::start(|_| (200, r#"{"openai": {}}"#.into())).await;

    let error = FetchModelPrices::execute(&adapter(&server.url))
        .await
        .unwrap_err();

    assert!(
        matches!(&error, ProviderError::RequestFailed(said) if said.contains("no prices")),
        "{error}"
    );
}

#[test]
fn the_app_comes_with_the_prices_of_every_provider_of_the_catalog() {
    let prices = ListBundledPrices::execute(&adapter("http://unused"));

    for spec in ProviderSpec::catalog() {
        assert!(
            prices.iter().any(|price| price.model.provider == spec.id),
            "{}",
            spec.id
        );
    }
}

/// Before a release: `cargo test -p cyrano-infrastructure update_bundled_prices -- --ignored`.
#[tokio::test]
#[ignore = "needs the network, and writes the prices that come with the app"]
async fn update_bundled_prices() {
    let prices = FetchModelPrices::execute(&adapter(ModelsDevClient::URL))
        .await
        .unwrap();

    // A line for each model, so that a change of price is easy to see.
    let lines: Vec<String> = prices
        .iter()
        .map(|price| serde_json::to_string(price).unwrap())
        .collect();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("adapters/usage/bundled_prices.json");
    std::fs::write(path, format!("[\n{}\n]\n", lines.join(",\n"))).unwrap();
}
