use super::*;
use cyrano_domain::entities::Settings;
use cyrano_domain::repositories::MockSettingsRepository;

fn saved() -> Settings {
    Settings {
        worktree_per_agent: false,
        ..Settings::default()
    }
}

#[tokio::test]
async fn it_gives_what_is_stored() {
    let mut settings = MockSettingsRepository::default();
    settings.expect_get().times(1).returning(|| Ok(saved()));
    let use_case = GetSettingsUseCase::new(GetSettingsUseCaseDeps {
        settings: Arc::new(settings),
    });

    let response = use_case.execute().await;

    assert_eq!(response.unwrap().settings, saved());
}
