use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::CatalogEntryResponse;
use cyrano_application::response::SearchRegistryUseCaseResponse;
use cyrano_application::use_cases::plugins::MockSearchRegistryUseCase;
use cyrano_domain::entities::CatalogEntry;
use cyrano_domain::value_objects::PluginSpec;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(search_registry: MockSearchRegistryUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(search_registry);
    app
}

fn request(cursor: Option<&str>) -> SearchRegistryCommandRequest {
    SearchRegistryCommandRequest {
        search: "files".into(),
        cursor: cursor.map(Into::into),
    }
}

fn entry() -> CatalogEntry {
    CatalogEntry {
        id: "dev.files".into(),
        name: "Files".into(),
        description: "Reads files".into(),
        spec: PluginSpec::always_skill("Be brief."),
        category: None,
        homepage: None,
        inputs: vec![],
    }
}

#[tokio::test]
async fn the_ui_gets_what_is_found_from_the_page_asked_for() {
    for cursor in [None, Some("page-2")] {
        let mut search_registry = MockSearchRegistryUseCase::default();
        search_registry
            .expect_execute()
            .withf(move |request| (request.search.as_str(), request.cursor.as_deref()) == ("files", cursor))
            .times(1)
            .returning(|_| {
                Ok(SearchRegistryUseCaseResponse {
                    entries: vec![entry()],
                    next_cursor: Some("page-3".into()),
                })
            });
        let app = app_with(search_registry);

        let response = search_registry_command(app.state(), request(cursor))
            .await
            .unwrap();

        assert_eq!(
            to_value(&response).unwrap(),
            json!({"entries": [CatalogEntryResponse::from(entry())], "nextCursor": "page-3"}),
            "{cursor:?}"
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut search_registry = MockSearchRegistryUseCase::default();
    search_registry.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Unavailable,
            "the registry does not answer",
        ))
    });
    let app = app_with(search_registry);

    let error = search_registry_command(app.state(), request(None))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the registry does not answer")
    );
}
