use super::*;
use crate::response::ListActivePluginsServiceResponse;
use crate::services::MockListActivePluginsService;
use cyrano_domain::entities::{Plugin, PluginId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::value_objects::{HookEvent, SkillUse};
use time::OffsetDateTime;
use uuid::Uuid;

fn plugin(name: &str, spec: PluginSpec) -> Plugin {
    let id = PluginId(Uuid::nil());
    Plugin::new(id, name, "For Rust", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap()
}

async fn list(active: MockListActivePluginsService) -> Vec<Skill> {
    let service = ListPluginSkillsService::new(ListPluginSkillsServiceDeps {
        active: Arc::new(active),
    });
    service.execute().await
}

#[tokio::test]
async fn the_skills_that_are_on_feed_the_prompt() {
    let skill = PluginSpec::Skill {
        content: "Prefer iterators.".into(),
        applies: SkillUse::WhenRelevant,
        files: vec!["style.md".into()],
    };
    let hook = PluginSpec::Hook {
        event: HookEvent::PreToolUse,
        tools: vec![],
        pattern: None,
        command: "check".into(),
    };
    let plugins = vec![plugin("Check", hook), plugin("Rust style", skill)];
    let mut active = MockListActivePluginsService::default();
    active
        .expect_execute()
        .times(1)
        .return_once(|| Ok(ListActivePluginsServiceResponse { plugins }));

    let skills = list(active).await;

    let expected = Skill {
        id: PluginId(Uuid::nil()),
        name: "Rust style".into(),
        description: "For Rust".into(),
        content: "Prefer iterators.".into(),
        applies: SkillUse::WhenRelevant,
        files: vec!["style.md".into()],
    };
    assert_eq!(skills, [expected]);
}

/// The agent works without them.
#[tokio::test]
async fn plugins_that_can_not_be_read_give_no_skills() {
    let mut active = MockListActivePluginsService::default();
    active
        .expect_execute()
        .times(1)
        .returning(|| Err(StorageError::unavailable("disk full").into()));

    let skills = list(active).await;

    assert_eq!(skills, []);
}
