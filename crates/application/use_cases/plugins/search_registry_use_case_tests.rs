use super::*;
use cyrano_domain::entities::{CatalogEntry, CatalogPage};
use cyrano_domain::exceptions::PluginError;
use cyrano_domain::ports::MockSearchPluginRegistry;
use cyrano_domain::value_objects::PluginSpec;
use cyrano_shared::errors::ErrorKind;

fn page() -> CatalogPage {
    let entry = CatalogEntry {
        id: "brief".into(),
        name: "Brief".into(),
        description: "Short replies".into(),
        spec: PluginSpec::always_skill("Be brief."),
        category: None,
        homepage: None,
        inputs: vec![],
    };
    CatalogPage {
        entries: vec![entry],
        next_cursor: Some("page-3".into()),
    }
}

/// `page()`, when it is asked for this search and cursor.
fn registry(search: &'static str, cursor: Option<&'static str>) -> MockSearchPluginRegistry {
    let mut registry = MockSearchPluginRegistry::default();
    registry
        .expect_execute()
        .withf(move |input| (input.search, input.cursor) == (search, cursor))
        .times(1)
        .returning(|_| Ok(page()));
    registry
}

async fn search(
    registry: MockSearchPluginRegistry,
    search: &str,
    cursor: Option<&str>,
) -> Result<SearchRegistryUseCaseResponse, DomainError> {
    let use_case = SearchRegistryUseCase::new(SearchRegistryUseCaseDeps {
        registry: Arc::new(registry),
    });
    let request = SearchRegistryUseCaseRequest {
        search: search.into(),
        cursor: cursor.map(String::from),
    };
    use_case.execute(request).await
}

#[tokio::test]
async fn it_looks_for_the_text_from_where_the_page_before_ended() {
    for (text, cursor, asked) in [
        (" git ", None, ("git", None)),
        ("ñañ", Some(""), ("ñañ", None)),
        ("git", Some("page-2"), ("git", Some("page-2"))),
    ] {
        let found = search(registry(asked.0, asked.1), text, cursor).await.unwrap();

        assert_eq!(found.entries, page().entries, "{text:?}, {cursor:?}");
        assert_eq!(found.next_cursor, page().next_cursor, "{text:?}, {cursor:?}");
    }
}

#[tokio::test]
async fn a_search_the_registry_would_refuse_finds_nothing() {
    for text in ["", " gi "] {
        let found = search(MockSearchPluginRegistry::default(), text, None).await;

        let nothing = SearchRegistryUseCaseResponse {
            entries: vec![],
            next_cursor: None,
        };
        assert_eq!(found, Ok(nothing), "{text:?}");
    }
}

#[tokio::test]
async fn a_registry_that_can_not_be_reached_is_an_error() {
    let mut registry = MockSearchPluginRegistry::default();
    registry
        .expect_execute()
        .times(1)
        .returning(|_| Err(PluginError::registry_unavailable("offline")));

    let error = search(registry, "github", None).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
