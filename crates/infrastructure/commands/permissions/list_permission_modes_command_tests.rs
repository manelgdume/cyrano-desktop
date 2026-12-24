use super::*;
use cyrano_application::response::{ListPermissionModesUseCaseResponse, PermissionModeInfo};
use cyrano_application::use_cases::permissions::MockListPermissionModesUseCase;
use cyrano_domain::value_objects::PermissionMode;
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(list_permission_modes: MockListPermissionModesUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_permission_modes);
    app
}

fn info(mode: PermissionMode) -> PermissionModeInfo {
    PermissionModeInfo {
        mode,
        label: "A mode",
        description: "What it asks for.",
        instructions: "Ask first.",
        risky: true,
    }
}

#[test]
fn the_ui_gets_every_mode_and_what_it_means() {
    for (mode, expected) in [
        (PermissionMode::AlwaysAsk, "always_ask"),
        (PermissionMode::Allowlist, "allowlist"),
        (PermissionMode::NeverAsk, "never_ask"),
    ] {
        let mut list_permission_modes = MockListPermissionModesUseCase::default();
        list_permission_modes
            .expect_execute()
            .times(1)
            .returning(move || ListPermissionModesUseCaseResponse {
                modes: vec![info(mode)],
            });
        let app = app_with(list_permission_modes);

        let response = list_permission_modes_command(app.state()).unwrap();

        assert_eq!(
            to_value(&response).unwrap(),
            json!({"modes": [{
                "mode": expected,
                "label": "A mode",
                "description": "What it asks for.",
                "instructions": "Ask first.",
                "risky": true,
            }]})
        );
    }
}
