use super::*;
use cyrano_domain::entities::{ModelPrice, PriceTier};
use cyrano_domain::value_objects::{ModelRef, TokenRates};
use time::{Duration, OffsetDateTime};

fn list(day: i64, input: u64) -> PriceList {
    let rates = TokenRates {
        input,
        output: 2,
        cache_read: 3,
        cache_write: 4,
    };
    PriceList {
        checked_at: OffsetDateTime::UNIX_EPOCH + Duration::days(day),
        prices: vec![ModelPrice {
            model: ModelRef::new("openai", "gpt-5.5"),
            rates,
            tiers: vec![PriceTier { above: 5, rates }],
            fast: Some(rates),
        }],
    }
}

#[tokio::test]
async fn only_the_last_list_is_kept() {
    let database = Arc::new(SqliteClient::open_in_memory().await.unwrap());
    let lists = SqlitePriceListRepository::new(SqlitePriceListRepositoryDeps { database });
    assert_eq!(lists.get().await, Ok(None));

    lists.save(&list(1, 10)).await.unwrap();
    lists.save(&list(2, 20)).await.unwrap();

    assert_eq!(lists.get().await, Ok(Some(list(2, 20))));
}
