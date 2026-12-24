use super::*;
use cyrano_domain::value_objects::ModelFamily;

fn error(kind: ProviderKind, base_url: Option<&str>, api_key: Option<&str>) -> Option<String> {
    let config = ProviderConfig {
        id: "acme".into(),
        label: "Acme".into(),
        kind,
        family: ModelFamily::Open,
        base_url: base_url.map(Into::into),
        api_key: api_key.map(Into::into),
        local: false,
    };

    LlmClientFactory::new()
        .create(&config)
        .err()
        .map(|error| error.to_string())
}

#[test]
fn a_provider_that_needs_a_key_has_no_client_without_one() {
    for kind in [
        ProviderKind::Anthropic,
        ProviderKind::Gemini,
        ProviderKind::OpenAiResponses,
    ] {
        for key in [None, Some("")] {
            let error = error(kind, Some("http://localhost"), key).unwrap();
            assert!(error.contains("no API key for Acme"), "{kind:?}: {error}");
        }
    }
}

#[test]
fn a_provider_that_is_reached_at_its_url_has_no_client_without_one() {
    for kind in [
        ProviderKind::Gemini,
        ProviderKind::OpenAiResponses,
        ProviderKind::OpenAiCompatible,
        ProviderKind::Ollama,
    ] {
        let error = error(kind, None, Some("key")).unwrap();
        assert!(error.contains("Acme has no base URL"), "{kind:?}: {error}");
    }
}

#[test]
fn every_kind_has_a_client_with_what_it_needs() {
    for kind in [
        ProviderKind::Anthropic,
        ProviderKind::Gemini,
        ProviderKind::OpenAiResponses,
        ProviderKind::OpenAiCompatible,
        ProviderKind::Ollama,
    ] {
        assert_eq!(
            error(kind, Some("http://localhost"), Some("key")),
            None,
            "{kind:?}"
        );
    }
}
