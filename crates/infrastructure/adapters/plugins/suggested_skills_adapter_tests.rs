use super::*;
use cyrano_domain::value_objects::SkillSource;
use std::collections::HashSet;

/// So the app knows which ones are installed.
#[test]
fn each_skill_has_the_id_its_plugin_gets_when_it_is_brought_from_its_source() {
    let skills = SuggestedSkillsAdapter::new().execute();

    for skill in &skills {
        let source = SkillSource::parse(&skill.source).unwrap();
        assert_eq!(source.id_of(&skill.path), skill.id, "{}", skill.name);
    }
    let ids: HashSet<_> = skills.iter().map(|skill| &skill.id).collect();
    assert_eq!(ids.len(), skills.len());
}
