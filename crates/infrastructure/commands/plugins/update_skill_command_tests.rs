use super::*;
use crate::ipc::IpcErrorKind;
use crate::request::SkillUseRequest;
use cyrano_application::use_cases::plugins::MockUpdateSkillUseCase;
use cyrano_domain::entities::PluginId;
use cyrano_domain::value_objects::SkillUse;
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const SKILL: PluginId = PluginId(Uuid::from_u128(1));

fn app_with(update_skill: MockUpdateSkillUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(update_skill);
    app
}

fn request(plugin_id: &str) -> UpdateSkillCommandRequest {
    UpdateSkillCommandRequest {
        plugin_id: plugin_id.into(),
        name: "Brief".into(),
        description: "For replies".into(),
        content: "Be brief.".into(),
        applies: SkillUseRequest::Always,
    }
}

#[tokio::test]
async fn it_changes_the_skill() {
    let mut update_skill = MockUpdateSkillUseCase::default();
    update_skill
        .expect_execute()
        .withf(|request| {
            let expected = UpdateSkillUseCaseRequest {
                id: SKILL,
                name: "Brief".into(),
                description: "For replies".into(),
                content: "Be brief.".into(),
                applies: SkillUse::Always,
            };
            *request == expected
        })
        .times(1)
        .returning(|_| Ok(()));
    let app = app_with(update_skill);

    let result = update_skill_command(app.state(), request(&SKILL.to_string())).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn a_plugin_that_is_not_an_id_is_refused() {
    let app = app_with(MockUpdateSkillUseCase::default());

    let error = update_skill_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(error.kind, IpcErrorKind::InvalidInput);
}
