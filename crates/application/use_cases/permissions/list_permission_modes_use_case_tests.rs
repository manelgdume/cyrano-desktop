use super::*;

#[test]
fn every_mode_is_listed_in_order_with_its_texts() {
    let modes = ListPermissionModesUseCase::new().execute().modes;

    let listed: Vec<_> = modes.iter().map(|info| info.mode).collect();
    assert_eq!(listed, PermissionMode::ALL);
    for info in &modes {
        assert_eq!(info.label, info.mode.label(), "{:?}", info.mode);
        assert_eq!(info.description, info.mode.description(), "{:?}", info.mode);
        assert_eq!(
            info.instructions,
            info.mode.prompt_instructions(),
            "{:?}",
            info.mode
        );
    }
}

#[test]
fn only_one_mode_is_risky() {
    let modes = ListPermissionModesUseCase::new().execute().modes;

    assert_eq!(modes.iter().filter(|info| info.risky).count(), 1);
}
