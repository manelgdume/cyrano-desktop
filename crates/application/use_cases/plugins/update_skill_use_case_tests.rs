use super::*;
use crate::response::GetPluginServiceResponse;
use crate::services::{MockCheckSkillNameService, MockGetPluginService};
use cyrano_domain::entities::{Plugin, PluginId};
use cyrano_domain::ports::MockEmitEvent;
use cyrano_domain::repositories::MockPluginRepository;
use cyrano_domain::value_objects::{PluginSpec, SkillUse};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const SKILL: PluginId = PluginId(Uuid::from_u128(1));

fn skill(name: &str, content: &str) -> Plugin {
    let spec = PluginSpec::always_skill(content);
    Plugin::new(SKILL, name, "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap()
}

/// Renames the skill `Brief`, once its new name is checked.
async fn rename(
    name_checked: Result<(), DomainError>,
    plugins: MockPluginRepository,
    events: MockEmitEvent,
) -> Result<(), DomainError> {
    let mut get_plugin = MockGetPluginService::default();
    get_plugin
        .expect_execute()
        .withf(|request| request.id == SKILL)
        .times(1)
        .returning(|_| {
            let plugin = skill("Brief", "Be brief.");
            Ok(GetPluginServiceResponse { plugin })
        });
    let mut check_name = MockCheckSkillNameService::default();
    check_name
        .expect_execute()
        .withf(|request| (request.name, request.id) == ("Short", SKILL))
        .times(1)
        .return_const(name_checked);
    let use_case = UpdateSkillUseCase::new(UpdateSkillUseCaseDeps {
        get_plugin: Arc::new(get_plugin),
        check_name: Arc::new(check_name),
        plugins: Arc::new(plugins),
        events: Arc::new(events),
    });
    let request = UpdateSkillUseCaseRequest {
        id: SKILL,
        name: "Short".into(),
        description: String::new(),
        content: "Be short.".into(),
        applies: SkillUse::Always,
    };
    use_case.execute(request).await
}

#[tokio::test]
async fn a_skill_is_saved_with_its_new_words_and_announced() {
    let mut plugins = MockPluginRepository::default();
    plugins
        .expect_save()
        .with(eq(skill("Short", "Be short.")))
        .times(1)
        .returning(|_| Ok(()));
    let mut events = MockEmitEvent::default();
    events
        .expect_execute()
        .with(eq(DomainEvent::PluginsUpdated))
        .times(1)
        .return_const(());

    let result = rename(Ok(()), plugins, events).await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn the_name_of_another_skill_is_refused() {
    let taken = DomainError::new(ErrorKind::InvalidInput, "taken");

    let result = rename(
        Err(taken.clone()),
        MockPluginRepository::default(),
        MockEmitEvent::default(),
    )
    .await;

    assert_eq!(result, Err(taken));
}
