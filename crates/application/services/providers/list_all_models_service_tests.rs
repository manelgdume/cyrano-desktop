use super::*;
use crate::response::{
    BuildProviderConfigServiceResponse, ListProviderSpecsServiceResponse, ReadProviderKeyServiceResponse,
};
use crate::services::{
    MockBuildProviderConfigService, MockListProviderSpecsService, MockReadProviderKeyService,
};
use cyrano_domain::entities::{ProviderConfig, Settings};
use cyrano_domain::exceptions::{ProviderError, ProviderResult, SecretError};
use cyrano_domain::ports::{MockCurrentTime, MockListLlmModels};
use cyrano_domain::repositories::{MockCachedModelsRepository, MockSettingsRepository};
use cyrano_domain::value_objects::{ModelFamily, ModelInputs, ModelOptions, ModelRef, ProviderKind};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;

const NOW: OffsetDateTime = OffsetDateTime::UNIX_EPOCH.saturating_add(Duration::HOUR);
const SEES_NOTHING: ModelInputs = ModelInputs {
    images: false,
    pdfs: false,
    videos: false,
};

#[derive(Default)]
struct Mocks {
    settings: MockSettingsRepository,
    specs: MockListProviderSpecsService,
    keys: MockReadProviderKeyService,
    build: MockBuildProviderConfigService,
    list_models: MockListLlmModels,
    cached: MockCachedModelsRepository,
    clock: MockCurrentTime,
}

impl Mocks {
    /// With this list from the last time, at `NOW`.
    fn with_cached(cached: Option<CachedModels>) -> Self {
        let mut mocks = Self::default();
        mocks.clock.expect_execute().return_const(NOW);
        mocks.cached.expect_get().times(1).return_once(|| Ok(cached));
        mocks
    }

    /// With nothing cached and these providers; Google is the only one without a key.
    fn with_providers(ids: &'static [&'static str]) -> Self {
        let mut mocks = Self::with_cached(None);
        mocks.add_providers(ids);
        mocks
    }

    fn add_providers(&mut self, ids: &'static [&'static str]) {
        self.settings
            .expect_get()
            .times(1)
            .returning(|| Ok(Settings::default()));
        self.specs
            .expect_execute()
            .withf(|request| *request.settings == Settings::default())
            .times(1)
            .returning(|_| ListProviderSpecsServiceResponse {
                specs: ids.iter().map(|id| provider(id)).collect(),
            });
        self.keys.expect_execute().returning(|request| {
            Ok(ReadProviderKeyServiceResponse {
                key: (request.provider_id != ProviderSpec::GOOGLE).then(|| "s3cret".into()),
            })
        });
    }

    /// `id` is asked, with its own configuration.
    fn expect_asked(&mut self, id: &'static str, answer: ProviderResult<Vec<ModelInfo>>) {
        self.build
            .expect_execute()
            .withf(move |request| *request.spec == provider(id))
            .times(1)
            .returning(move |_| Ok(BuildProviderConfigServiceResponse { config: config(id) }));
        self.list_models
            .expect_execute()
            .with(eq(config(id)))
            .times(1)
            .return_once(|_| answer);
    }

    fn service(self) -> ListAllModelsService {
        ListAllModelsService::new(ListAllModelsServiceDeps {
            settings: Arc::new(self.settings),
            specs: Arc::new(self.specs),
            keys: Arc::new(self.keys),
            build: Arc::new(self.build),
            list_models: Arc::new(self.list_models),
            cached: Arc::new(self.cached),
            clock: Arc::new(self.clock),
        })
    }
}

/// Ollama is on this machine, any other is in the cloud and needs a key.
fn provider(id: &str) -> ProviderSpec {
    ProviderSpec {
        needs_key: id != ProviderSpec::OLLAMA,
        ..ProviderSpec::local(id, id, "http://provider/v1")
    }
}

fn config(provider_id: &str) -> ProviderConfig {
    ProviderConfig {
        id: provider_id.into(),
        label: provider_id.into(),
        kind: ProviderKind::OpenAiCompatible,
        family: ModelFamily::Open,
        base_url: None,
        api_key: None,
        local: false,
    }
}

fn model(key: &str) -> ModelInfo {
    ModelInfo {
        model: ModelRef::parse(key).unwrap(),
        label: key.into(),
        context_window: 1000,
        local: false,
        options: ModelOptions::default(),
        inputs: Some(SEES_NOTHING),
    }
}

fn list_from(age: Duration) -> CachedModels {
    CachedModels {
        fetched_at: NOW - age,
        models: vec![model("ollama/old")],
    }
}

#[tokio::test]
async fn the_models_of_every_provider_with_a_key_or_without_need_of_one_are_listed_and_kept() {
    let mut mocks = Mocks::with_providers(&[
        ProviderSpec::OPENROUTER,
        ProviderSpec::GOOGLE,
        ProviderSpec::OLLAMA,
    ]);
    mocks.expect_asked(ProviderSpec::OPENROUTER, Ok(vec![model("openrouter/a")]));
    mocks.expect_asked(
        ProviderSpec::OLLAMA,
        Ok(vec![model("ollama/b"), model("ollama/c")]),
    );
    let expected = vec![model("openrouter/a"), model("ollama/b"), model("ollama/c")];
    mocks
        .cached
        .expect_save()
        .with(eq(CachedModels {
            fetched_at: NOW,
            models: expected.clone(),
        }))
        .times(1)
        .returning(|_| Ok(()));

    let response = mocks.service().execute().await.unwrap();

    assert_eq!(response.models, expected);
}

#[tokio::test]
async fn a_provider_that_can_not_be_reached_does_not_lose_the_others() {
    let mut mocks =
        Mocks::with_providers(&[ProviderSpec::OPENROUTER, ProviderSpec::XAI, ProviderSpec::OLLAMA]);
    mocks
        .build
        .expect_execute()
        .withf(|request| request.spec.id == ProviderSpec::OPENROUTER)
        .times(1)
        .returning(|_| Err(ProviderError::MissingKey("OpenRouter".into()).into()));
    let down = ProviderError::request_failed("xAI is down");
    mocks.expect_asked(ProviderSpec::XAI, Err(down));
    mocks.expect_asked(ProviderSpec::OLLAMA, Ok(vec![model("ollama/b")]));
    mocks.cached.expect_save().times(1).returning(|_| Ok(()));

    let response = mocks.service().execute().await.unwrap();

    assert_eq!(response.models, [model("ollama/b")]);
}

#[tokio::test]
async fn each_model_says_what_it_takes_and_the_provider_knows_best() {
    let mut mocks = Mocks::with_providers(&[ProviderSpec::ANTHROPIC]);
    let unknown = ModelInfo {
        inputs: None,
        ..model("anthropic/claude-opus-5-5")
    };
    // Its name says it sees images; its provider says it does not.
    let known = model("ollama/llava");
    mocks.expect_asked(ProviderSpec::ANTHROPIC, Ok(vec![unknown, known]));
    mocks.cached.expect_save().times(1).returning(|_| Ok(()));

    let response = mocks.service().execute().await.unwrap();

    assert!(response.models[0].options.fast);
    assert!(response.models[0].inputs.unwrap().pdfs);
    assert_eq!(response.models[1].inputs, Some(SEES_NOTHING));
}

#[tokio::test]
async fn a_list_from_the_last_two_minutes_is_given_again() {
    for age in [Duration::ZERO, Duration::seconds(119)] {
        let mocks = Mocks::with_cached(Some(list_from(age)));

        let response = mocks.service().execute().await.unwrap();

        assert_eq!(response.models, [model("ollama/old")], "{age}");
    }
}

#[tokio::test]
async fn an_older_list_is_fetched_again() {
    let mut mocks = Mocks::with_cached(Some(list_from(MODELS_TTL)));
    mocks.add_providers(&[ProviderSpec::OLLAMA]);
    mocks.expect_asked(ProviderSpec::OLLAMA, Ok(vec![model("ollama/new")]));
    mocks.cached.expect_save().times(1).returning(|_| Ok(()));

    let response = mocks.service().execute().await.unwrap();

    assert_eq!(response.models, [model("ollama/new")]);
}

/// It would hide the models of every provider for two minutes.
#[tokio::test]
async fn no_list_is_kept_if_the_keys_can_not_be_read() {
    let mut mocks = Mocks::with_cached(None);
    mocks
        .settings
        .expect_get()
        .times(1)
        .returning(|| Ok(Settings::default()));
    mocks
        .specs
        .expect_execute()
        .times(1)
        .returning(|_| ListProviderSpecsServiceResponse {
            specs: vec![provider(ProviderSpec::XAI)],
        });
    mocks
        .keys
        .expect_execute()
        .withf(|request| request.provider_id == ProviderSpec::XAI)
        .times(1)
        .returning(|_| Err(SecretError::unavailable("the keychain is locked").into()));

    let error = mocks.service().execute().await.err().unwrap();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
