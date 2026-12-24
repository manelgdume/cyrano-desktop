use super::*;
use cyrano_domain::entities::ModelPrice;
use cyrano_domain::exceptions::{ProviderError, StorageError};
use cyrano_domain::ports::{MockCurrentTime, MockFetchModelPrices, MockListBundledPrices};
use cyrano_domain::repositories::MockPriceListRepository;
use cyrano_domain::value_objects::{ModelRef, TokenRates};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use time::Duration;

const NOW: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;

fn model() -> ModelRef {
    ModelRef::new("openai", "gpt-5.5")
}

fn price(input: u64) -> ModelPrice {
    ModelPrice {
        model: model(),
        rates: TokenRates {
            input,
            output: 1,
            cache_read: 1,
            cache_write: 1,
        },
        tiers: Vec::new(),
        fast: None,
    }
}

/// A list checked some hours ago.
fn list(hours: i64, input: u64) -> PriceList {
    PriceList {
        checked_at: NOW - Duration::hours(hours),
        prices: vec![price(input)],
    }
}

/// A repository with `saved`, which is given these lists, in order.
fn lists(saved: Option<PriceList>, expected: Vec<PriceList>) -> MockPriceListRepository {
    let mut lists = MockPriceListRepository::default();
    lists.expect_get().times(1).returning(move || Ok(saved.clone()));
    let mut order = Sequence::new();
    for list in expected {
        lists
            .expect_save()
            .with(eq(list))
            .times(1)
            .in_sequence(&mut order)
            .returning(|_| Ok(()));
    }
    lists
}

fn downloads(prices: Result<Vec<ModelPrice>, ProviderError>) -> MockFetchModelPrices {
    let mut fetch = MockFetchModelPrices::default();
    fetch.expect_execute().times(1).return_once(move || prices);
    fetch
}

fn bundled(input: u64) -> MockListBundledPrices {
    let mut bundled = MockListBundledPrices::default();
    bundled
        .expect_execute()
        .times(1)
        .returning(move || vec![price(input)]);
    bundled
}

async fn find(
    model: &ModelRef,
    list: MockPriceListRepository,
    bundled: MockListBundledPrices,
    fetch: MockFetchModelPrices,
) -> Result<Option<ModelPrice>, DomainError> {
    let mut clock = MockCurrentTime::default();
    clock.expect_execute().return_const(NOW);
    let service = FindModelPriceService::new(FindModelPriceServiceDeps {
        list: Arc::new(list),
        bundled: Arc::new(bundled),
        fetch: Arc::new(fetch),
        clock: Arc::new(clock),
    });
    let response = service.execute(FindModelPriceServiceRequest { model }).await?;
    Ok(response.price)
}

#[tokio::test]
async fn todays_list_is_used_as_it_is() {
    for (asked, expected) in [
        (model(), Some(price(5))),
        (ModelRef::new("openai", "unknown"), None),
    ] {
        let lists = lists(Some(list(23, 5)), vec![]);

        let found = find(
            &asked,
            lists,
            MockListBundledPrices::default(),
            MockFetchModelPrices::default(),
        )
        .await;

        assert_eq!(found, Ok(expected), "{asked}");
    }
}

#[tokio::test]
async fn an_old_list_is_replaced_and_the_check_is_noted_first() {
    let lists = lists(Some(list(24, 5)), vec![list(0, 5), list(0, 7)]);

    let found = find(
        &model(),
        lists,
        MockListBundledPrices::default(),
        downloads(Ok(vec![price(7)])),
    )
    .await;

    assert_eq!(found, Ok(Some(price(7))));
}

#[tokio::test]
async fn without_a_connection_the_last_prices_are_used() {
    for (saved, bundled, expected) in [
        (Some(list(48, 5)), MockListBundledPrices::default(), 5),
        (None, bundled(3), 3),
    ] {
        let lists = lists(saved, vec![list(0, expected)]);
        let offline = downloads(Err(ProviderError::request_failed("no connection")));

        let found = find(&model(), lists, bundled, offline).await;

        assert_eq!(found, Ok(Some(price(expected))));
    }
}

/// Or it would be asked for on every call.
#[tokio::test]
async fn nothing_is_downloaded_when_the_check_cannot_be_noted() {
    let mut lists = lists(Some(list(48, 5)), vec![]);
    lists
        .expect_save()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("the disk is full")));

    let error = find(
        &model(),
        lists,
        MockListBundledPrices::default(),
        MockFetchModelPrices::default(),
    )
    .await
    .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
