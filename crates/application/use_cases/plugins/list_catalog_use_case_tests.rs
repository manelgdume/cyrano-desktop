use super::*;
use cyrano_domain::entities::{CatalogEntry, SuggestedSkill};
use cyrano_domain::ports::{MockListCuratedPlugins, MockListSuggestedSkills};
use cyrano_domain::value_objects::{PluginCategory, PluginSpec};

#[test]
fn it_gives_the_plugins_and_the_skills_the_app_suggests() {
    let entry = CatalogEntry {
        id: "brief".into(),
        name: "Brief".into(),
        description: "Short replies".into(),
        spec: PluginSpec::always_skill("Be brief."),
        category: None,
        homepage: None,
        inputs: vec![],
    };
    let mut curated = MockListCuratedPlugins::default();
    curated
        .expect_execute()
        .times(1)
        .return_const(vec![entry.clone()]);
    let skill = SuggestedSkill {
        id: "https://github.com/acme/skills#pdf".into(),
        name: "PDF".into(),
        description: "For PDFs".into(),
        category: PluginCategory::Code,
        source: "https://github.com/acme/skills/tree/main/pdf".into(),
        path: "pdf".into(),
    };
    let mut suggested_skills = MockListSuggestedSkills::default();
    suggested_skills
        .expect_execute()
        .times(1)
        .return_const(vec![skill.clone()]);
    let use_case = ListCatalogUseCase::new(ListCatalogUseCaseDeps {
        curated: Arc::new(curated),
        suggested_skills: Arc::new(suggested_skills),
    });

    let response = use_case.execute();

    assert_eq!(response.entries, [entry]);
    assert_eq!(response.skills, [skill]);
}
