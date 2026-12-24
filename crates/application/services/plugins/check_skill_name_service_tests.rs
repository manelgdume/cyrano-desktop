use super::*;
use cyrano_domain::entities::{Plugin, PluginId};
use cyrano_domain::repositories::MockPluginRepository;
use cyrano_domain::value_objects::{HookEvent, PluginSpec};
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

const SKILL: PluginId = PluginId(Uuid::from_u128(1));
const HOOK: PluginId = PluginId(Uuid::from_u128(2));
const NEW: PluginId = PluginId(Uuid::from_u128(3));

fn installed() -> Vec<Plugin> {
    let hook = PluginSpec::Hook {
        event: HookEvent::RunEnded,
        tools: vec![],
        pattern: None,
        command: "beep".into(),
    };
    let skill = PluginSpec::always_skill("Read it.");
    [(SKILL, "PDF", skill), (HOOK, "Beep", hook)]
        .map(|(id, name, spec)| Plugin::new(id, name, "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap())
        .to_vec()
}

#[tokio::test]
async fn only_another_skill_can_have_the_name() {
    for (name, id, is_free) in [
        ("pdf ", NEW, false),
        ("PDF", SKILL, true),
        ("Beep", NEW, true),
        ("Word", NEW, true),
    ] {
        let mut plugins = MockPluginRepository::default();
        plugins.expect_list().times(1).returning(|| Ok(installed()));
        let service = CheckSkillNameService::new(CheckSkillNameServiceDeps {
            plugins: Arc::new(plugins),
        });

        let result = service.execute(CheckSkillNameServiceRequest { name, id }).await;

        let refused = result.err().map(|error| error.kind);
        assert_eq!(refused, (!is_free).then_some(ErrorKind::InvalidInput), "{name}");
    }
}
