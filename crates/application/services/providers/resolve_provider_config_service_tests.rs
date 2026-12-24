use super::*;
use crate::response::{BuildProviderConfigServiceResponse, ListProviderSpecsServiceResponse};
use crate::services::{MockBuildProviderConfigService, MockListProviderSpecsService};
use cyrano_domain::entities::{ProviderConfig, ProviderSpec, Settings};
use cyrano_domain::repositories::MockSettingsRepository;
use cyrano_shared::errors::ErrorKind;

/// Not the default ones, to tell that they are used.
fn settings() -> Settings {
    Settings {
        profile_name: Some("Ada".into()),
        ..Settings::default()
    }
}

fn lmstudio() -> ProviderSpec {
    ProviderSpec::local("lmstudio", "LM Studio", "http://localhost:1234/v1")
}

fn config() -> ProviderConfig {
    let spec = lmstudio();
    ProviderConfig {
        id: spec.id,
        label: spec.label,
        kind: spec.kind,
        family: spec.family,
        base_url: spec.base_url,
        api_key: Some("s3cret".into()),
        local: spec.local,
    }
}

/// With the cloud providers and LM Studio.
async fn resolve(
    build: MockBuildProviderConfigService,
    provider_id: &str,
) -> Result<ProviderConfig, DomainError> {
    let mut saved = MockSettingsRepository::default();
    saved.expect_get().times(1).returning(|| Ok(settings()));
    let mut specs = MockListProviderSpecsService::default();
    specs
        .expect_execute()
        .withf(|request| *request.settings == settings())
        .times(1)
        .returning(|_| {
            let mut specs = ProviderSpec::catalog();
            specs.push(lmstudio());
            ListProviderSpecsServiceResponse { specs }
        });
    let service = ResolveProviderConfigService::new(ResolveProviderConfigServiceDeps {
        settings: Arc::new(saved),
        specs: Arc::new(specs),
        build: Arc::new(build),
    });
    let response = service
        .execute(ResolveProviderConfigServiceRequest { provider_id })
        .await?;
    Ok(response.config)
}

#[tokio::test]
async fn a_provider_is_found_by_its_id() {
    let mut build = MockBuildProviderConfigService::default();
    build
        .expect_execute()
        .withf(|request| *request.spec == lmstudio())
        .times(1)
        .returning(|_| Ok(BuildProviderConfigServiceResponse { config: config() }));

    let found = resolve(build, "lmstudio").await;

    assert_eq!(found, Ok(config()));
}

#[tokio::test]
async fn a_provider_that_is_gone_is_not_found() {
    let error = resolve(MockBuildProviderConfigService::default(), "custom-1")
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
    assert!(error.message.contains("custom-1"), "{error}");
}

#[tokio::test]
async fn a_provider_without_its_key_says_so() {
    let mut build = MockBuildProviderConfigService::default();
    build
        .expect_execute()
        .times(1)
        .returning(|_| Err(ProviderError::MissingKey("LM Studio".into()).into()));

    let error = resolve(build, "lmstudio").await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("No API key for LM Studio"), "{error}");
}
