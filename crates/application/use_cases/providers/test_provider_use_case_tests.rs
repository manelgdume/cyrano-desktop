use super::*;
use crate::response::ResolveProviderConfigServiceResponse;
use crate::services::MockResolveProviderConfigService;
use cyrano_domain::entities::ProviderConfig;
use cyrano_domain::exceptions::ProviderError;
use cyrano_domain::ports::MockTestLlmProvider;
use cyrano_domain::value_objects::{ModelFamily, ProviderKind};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;

fn openai() -> ProviderConfig {
    ProviderConfig {
        id: "openai".into(),
        label: "OpenAI".into(),
        kind: ProviderKind::OpenAiResponses,
        family: ModelFamily::Gpt,
        base_url: None,
        api_key: Some("s3cret".into()),
        local: false,
    }
}

/// Tests `openai()`, which can be reached like this or not.
async fn run(
    config: Result<ProviderConfig, DomainError>,
    test: MockTestLlmProvider,
) -> Result<(), DomainError> {
    let mut resolve = MockResolveProviderConfigService::default();
    resolve
        .expect_execute()
        .withf(|request| request.provider_id == "openai")
        .times(1)
        .returning(move |_| {
            let config = config.clone()?;
            Ok(ResolveProviderConfigServiceResponse { config })
        });
    let use_case = TestProviderUseCase::new(TestProviderUseCaseDeps {
        config: Arc::new(resolve),
        test: Arc::new(test),
    });
    let request = TestProviderUseCaseRequest {
        provider_id: "openai",
    };
    use_case.execute(request).await
}

#[tokio::test]
async fn the_user_is_told_what_the_provider_answered() {
    let refused = ProviderError::request_failed("401 wrong key");
    for answer in [Ok(()), Err(refused)] {
        let mut test = MockTestLlmProvider::default();
        test.expect_execute()
            .with(eq(openai()))
            .times(1)
            .return_const(answer.clone());

        let result = run(Ok(openai()), test).await;

        assert_eq!(result, answer.map_err(DomainError::from));
    }
}

#[tokio::test]
async fn a_provider_without_its_key_is_not_called() {
    let missing = DomainError::from(ProviderError::MissingKey("OpenAI".into()));

    let error = run(Err(missing), MockTestLlmProvider::default())
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("No API key for OpenAI"), "{error}");
}
