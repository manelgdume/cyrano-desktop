use super::*;
use crate::response::FindModelPriceServiceResponse;
use crate::services::MockFindModelPriceService;
use cyrano_domain::entities::{ModelPrice, SessionId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::ports::{MockCurrentTime, MockGenerateId};
use cyrano_domain::repositories::MockUsageRepository;
use cyrano_domain::value_objects::{Cost, ModelFamily, ProviderKind, TokenRates};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));

/// OpenAI, or a server of the user's.
fn config(local: bool, api_key: Option<&str>) -> ProviderConfig {
    ProviderConfig {
        id: "openai".into(),
        label: "OpenAI".into(),
        kind: ProviderKind::OpenAiResponses,
        family: ModelFamily::Gpt,
        base_url: None,
        api_key: api_key.map(Into::into),
        local,
    }
}

fn cloud() -> ProviderConfig {
    config(false, Some("s3cret"))
}

fn model() -> ModelRef {
    ModelRef::new("openai", "gpt-5.5")
}

/// 100 tokens read and 10 written.
fn usage() -> Usage {
    Usage::from_prompt(100, 0, 0, 10)
}

fn call() -> BilledCall {
    BilledCall {
        served_by: Some("gpt-5.5".into()),
        usage: usage(),
        fast: false,
        reported_cost: None,
    }
}

/// `model()` costs a picodollar per token, and has no known price for its fast mode.
fn price() -> ModelPrice {
    ModelPrice {
        model: model(),
        rates: TokenRates {
            input: 1,
            output: 1,
            cache_read: 1,
            cache_write: 1,
        },
        tiers: Vec::new(),
        fast: None,
    }
}

fn prices(model: ModelRef, price: Option<ModelPrice>) -> MockFindModelPriceService {
    let mut find_price = MockFindModelPriceService::default();
    find_price
        .expect_execute()
        .withf(move |request| *request.model == model)
        .times(1)
        .returning(move |_| Ok(FindModelPriceServiceResponse { price: price.clone() }));
    find_price
}

fn entry(model: ModelRef, usage: Usage, charge: UsageCharge) -> UsageEntry {
    UsageEntry {
        id: UsageEntryId(Uuid::nil()),
        created_at: OffsetDateTime::UNIX_EPOCH,
        session_id: SESSION,
        model,
        usage,
        charge,
    }
}

/// A ledger that gets these entries, and no others.
fn ledger(entries: Vec<UsageEntry>) -> MockUsageRepository {
    let mut ledger = MockUsageRepository::default();
    for entry in entries {
        ledger
            .expect_create()
            .with(eq(entry))
            .times(1)
            .returning(|_| Ok(()));
    }
    ledger
}

async fn record(
    config: ProviderConfig,
    usage: RequestUsage,
    ledger: MockUsageRepository,
    find_price: MockFindModelPriceService,
) -> Result<(), DomainError> {
    let mut ids = MockGenerateId::default();
    ids.expect_execute().return_const(Uuid::nil());
    let mut clock = MockCurrentTime::default();
    clock.expect_execute().return_const(OffsetDateTime::UNIX_EPOCH);
    let service = RecordUsageService::new(RecordUsageServiceDeps {
        ledger: Arc::new(ledger),
        find_price: Arc::new(find_price),
        ids: Arc::new(ids),
        clock: Arc::new(clock),
    });
    service
        .execute(RecordUsageServiceRequest {
            session_id: SESSION,
            config: &config,
            model: &model(),
            usage,
        })
        .await
}

#[tokio::test]
async fn a_call_costs_its_tokens_at_the_price_of_the_day_when_there_is_one() {
    let fast = BilledCall { fast: true, ..call() };
    for (call, price, charge) in [
        (
            call(),
            Some(price()),
            UsageCharge::Priced(Cost::from_picodollars(110)),
        ),
        (call(), None, UsageCharge::Unpriced),
        (fast, Some(price()), UsageCharge::Unpriced),
    ] {
        let ledger = ledger(vec![entry(model(), usage(), charge)]);
        let usage = RequestUsage::Measured(vec![call]);

        let recorded = record(cloud(), usage, ledger, prices(model(), price)).await;

        assert_eq!(recorded, Ok(()), "{charge:?}");
    }
}

/// The price list is not even looked at.
#[tokio::test]
async fn what_is_known_without_a_price_needs_none() {
    let said = Cost::from_picodollars(7);
    let reported = BilledCall {
        reported_cost: Some(said),
        ..call()
    };
    let silent = BilledCall {
        usage: Usage::default(),
        ..call()
    };
    for (config, call, charge) in [
        (cloud(), reported.clone(), UsageCharge::Priced(said)),
        (cloud(), silent.clone(), UsageCharge::Unmeasured),
        (config(true, None), call(), UsageCharge::Free),
        (config(true, None), silent, UsageCharge::Free),
        (config(true, Some("key")), call(), UsageCharge::Unpriced),
        (config(true, Some("key")), reported, UsageCharge::Priced(said)),
    ] {
        let ledger = ledger(vec![entry(model(), call.usage, charge)]);
        let usage = RequestUsage::Measured(vec![call]);

        let recorded = record(config, usage, ledger, MockFindModelPriceService::default()).await;

        assert_eq!(recorded, Ok(()), "{charge:?}");
    }
}

#[tokio::test]
async fn a_reply_that_was_cut_is_counted_without_a_cost() {
    for (config, charge) in [
        (cloud(), UsageCharge::Unmeasured),
        (config(true, None), UsageCharge::Free),
    ] {
        let ledger = ledger(vec![entry(model(), Usage::default(), charge)]);

        let recorded = record(
            config,
            RequestUsage::Unmeasured,
            ledger,
            MockFindModelPriceService::default(),
        )
        .await;

        assert_eq!(recorded, Ok(()), "{charge:?}");
    }
}

#[tokio::test]
async fn a_call_is_of_the_model_that_served_it_whatever_its_date() {
    for (served_by, expected) in [
        (None, "gpt-5.5"),
        (Some(""), "gpt-5.5"),
        (Some("gpt-5.5-2026-04-23"), "gpt-5.5"),
        (Some("gpt-5.5-20260423"), "gpt-5.5"),
        (Some("gpt-5.5-mini"), "gpt-5.5-mini"),
        (Some("gpt-5.5-5"), "gpt-5.5-5"),
        (Some("gpt-6"), "gpt-6"),
    ] {
        let served = ModelRef::new("openai", expected);
        let ledger = ledger(vec![entry(served.clone(), usage(), UsageCharge::Unpriced)]);
        let call = BilledCall {
            served_by: served_by.map(Into::into),
            ..call()
        };

        let recorded = record(
            cloud(),
            RequestUsage::Measured(vec![call]),
            ledger,
            prices(served, None),
        )
        .await;

        assert_eq!(recorded, Ok(()), "{served_by:?}");
    }
}

#[tokio::test]
async fn a_request_billed_as_several_calls_makes_an_entry_for_each() {
    let reported = |picodollars| BilledCall {
        reported_cost: Some(Cost::from_picodollars(picodollars)),
        ..call()
    };
    let priced = |picodollars| UsageCharge::Priced(Cost::from_picodollars(picodollars));
    for calls in [vec![], vec![1, 2]] {
        let entries = calls
            .iter()
            .map(|cost| entry(model(), usage(), priced(*cost)))
            .collect();
        let usage = RequestUsage::Measured(calls.iter().map(|cost| reported(*cost)).collect());

        let recorded = record(
            cloud(),
            usage,
            ledger(entries),
            MockFindModelPriceService::default(),
        )
        .await;

        assert_eq!(recorded, Ok(()), "{calls:?}");
    }
}

#[tokio::test]
async fn a_ledger_that_cannot_be_written_says_so() {
    let mut ledger = MockUsageRepository::default();
    ledger
        .expect_create()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("the disk is full")));

    let error = record(
        cloud(),
        RequestUsage::Unmeasured,
        ledger,
        MockFindModelPriceService::default(),
    )
    .await
    .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
