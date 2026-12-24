use super::*;
use crate::response::ListProviderSpecsServiceResponse;
use crate::services::MockListProviderSpecsService;
use cyrano_domain::entities::{SessionUsage, Settings, UsageTotal};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::ports::MockCurrentTime;
use cyrano_domain::repositories::{MockSettingsRepository, MockUsageRepository};
use cyrano_domain::value_objects::{Cost, ModelRef, Usage, UsagePeriod};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::{Duration, OffsetDateTime};

const NOW: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;

fn total(cost: u64, tokens: u64) -> UsageTotal {
    UsageTotal {
        cost: Cost::from_picodollars(cost),
        usage: Usage::from_prompt(tokens, 0, 0, 0),
        calls: 1,
        ..UsageTotal::default()
    }
}

fn used(model: &str, total: UsageTotal) -> ModelUsage {
    ModelUsage {
        model: ModelRef::parse(model).unwrap(),
        total,
    }
}

async fn get(ledger: MockUsageRepository) -> Result<GetUsageUseCaseResponse, DomainError> {
    let mut settings = MockSettingsRepository::default();
    settings.expect_get().returning(|| Ok(Settings::default()));
    let mut specs = MockListProviderSpecsService::default();
    specs
        .expect_execute()
        .withf(|request| *request.settings == Settings::default())
        .returning(|_| ListProviderSpecsServiceResponse {
            specs: vec![ProviderSpec::local("ollama", "Ollama", "http://localhost")],
        });
    let mut clock = MockCurrentTime::default();
    clock.expect_execute().return_const(NOW);
    let use_case = GetUsageUseCase::new(GetUsageUseCaseDeps {
        ledger: Arc::new(ledger),
        settings: Arc::new(settings),
        specs: Arc::new(specs),
        clock: Arc::new(clock),
    });
    let period = UsagePeriod::Week;
    use_case.execute(GetUsageUseCaseRequest { period }).await
}

#[tokio::test]
async fn the_models_are_grouped_by_provider_from_the_most_expensive() {
    let since = Some(NOW - Duration::days(7));
    let mut ledger = MockUsageRepository::default();
    ledger
        .expect_sum_by_model()
        .with(eq(since))
        .times(1)
        .returning(|_| {
            Ok(vec![
                used("gone/a", total(5, 1)),
                used("xai/b", total(4, 1)),
                used("xai/c", total(3, 1)),
                used("ollama/d", total(0, 9)),
                used("lmstudio/e", total(0, 10)),
            ])
        });
    let deleted = SessionUsage {
        session: None,
        total: total(12, 22),
    };
    let sessions = vec![deleted.clone()];
    ledger
        .expect_sum_by_session()
        .with(eq(since))
        .times(1)
        .returning(move |_| Ok(sessions.clone()));

    let response = get(ledger).await.unwrap();

    let labels: Vec<(&str, u64)> = response
        .providers
        .iter()
        .map(|provider| (provider.label.as_str(), provider.total.cost.picodollars()))
        .collect();
    assert_eq!(labels, [("xai", 7), ("gone", 5), ("lmstudio", 0), ("Ollama", 0)]);
    assert_eq!(
        response.providers[0].models,
        [used("xai/b", total(4, 1)), used("xai/c", total(3, 1))]
    );
    assert_eq!((response.total.cost.picodollars(), response.total.calls), (12, 5));
    assert_eq!(response.sessions, [deleted]);
}

#[tokio::test]
async fn a_ledger_that_cannot_be_read_says_so() {
    let mut ledger = MockUsageRepository::default();
    ledger.expect_sum_by_model().times(1).returning(|_| Ok(vec![]));
    ledger
        .expect_sum_by_session()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("the database is locked")));

    let error = get(ledger).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
