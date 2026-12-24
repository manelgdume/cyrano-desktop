use super::*;
use cyrano_domain::value_objects::Theme;

#[tokio::test]
async fn they_are_the_defaults_until_some_are_saved() {
    let database = Arc::new(SqliteClient::open_in_memory().await.unwrap());
    let repository = SqliteSettingsRepository::new(SqliteSettingsRepositoryDeps { database });
    let light = Settings {
        profile_name: Some("Ada".into()),
        theme: Theme::Light,
        ..Settings::default()
    };

    assert_eq!(repository.get().await, Ok(Settings::default()));
    repository.save(&light).await.unwrap();
    assert_eq!(repository.get().await, Ok(light));
    repository.save(&Settings::default()).await.unwrap();

    assert_eq!(repository.get().await, Ok(Settings::default()));
}
