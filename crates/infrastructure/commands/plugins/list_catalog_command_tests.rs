use super::*;
use cyrano_application::response::ListCatalogUseCaseResponse;
use cyrano_application::use_cases::plugins::MockListCatalogUseCase;
use cyrano_domain::entities::{CatalogEntry, CatalogInput, SuggestedSkill};
use cyrano_domain::value_objects::{PluginCategory, PluginSpec};
use serde_json::{json, to_value};
use tauri::test::mock_app;
use tauri::Manager;

fn entry() -> CatalogEntry {
    CatalogEntry {
        id: "dev.files".into(),
        name: "Files".into(),
        description: "Reads files".into(),
        spec: PluginSpec::always_skill("Be brief."),
        category: Some(PluginCategory::WebSearch),
        homepage: Some("https://files.dev".into()),
        inputs: vec![CatalogInput {
            name: "TOKEN".into(),
            description: "Your key".into(),
            required: true,
            secret: false,
            default: Some("abc".into()),
            prefix: Some("Bearer ".into()),
        }],
    }
}

fn skill() -> SuggestedSkill {
    SuggestedSkill {
        id: "https://github.com/acme/skills#pdf".into(),
        name: "PDF".into(),
        description: "For PDFs".into(),
        category: PluginCategory::Code,
        source: "https://github.com/acme/skills/tree/main/pdf".into(),
        path: "pdf".into(),
    }
}

#[test]
fn the_ui_gets_the_entries_whole() {
    let mut list_catalog = MockListCatalogUseCase::default();
    list_catalog
        .expect_execute()
        .times(1)
        .returning(|| ListCatalogUseCaseResponse {
            entries: vec![entry()],
            skills: vec![skill()],
        });
    let app = mock_app();
    app.manage(list_catalog);

    let response = list_catalog_command(app.state()).unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({
            "entries": [{
                "id": "dev.files",
                "name": "Files",
                "description": "Reads files",
                "spec": {"kind": "skill", "content": "Be brief.", "applies": "always", "files": []},
                "category": "web_search",
                "homepage": "https://files.dev",
                "inputs": [{
                    "name": "TOKEN",
                    "description": "Your key",
                    "required": true,
                    "secret": false,
                    "default": "abc",
                    "prefix": "Bearer ",
                }],
            }],
            "skills": [{
                "id": "https://github.com/acme/skills#pdf",
                "name": "PDF",
                "description": "For PDFs",
                "category": "code",
                "source": "https://github.com/acme/skills/tree/main/pdf",
                "path": "pdf",
            }],
        })
    );
}
