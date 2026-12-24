use super::*;
use cyrano_domain::entities::{Settings, SettingsPatch};
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::MockSettingsRepository;
use cyrano_domain::value_objects::{Change, Theme};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex as Stored;

// Not `automock`: another update has to come while one is reading.
mockall::mock! {
    SlowSettings {}

    impl SettingsRepository for SlowSettings {
        fn get<'life0, 'async_trait>(
            &'life0 self,
        ) -> Pin<Box<dyn Future<Output = StorageResult<Settings>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait;

        fn save<'life0, 'life1, 'async_trait>(
            &'life0 self,
            settings: &'life1 Settings,
        ) -> Pin<Box<dyn Future<Output = StorageResult<()>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            'life1: 'async_trait,
            Self: 'async_trait;
    }
}

/// These settings, slow to be read.
fn slow_settings(stored: &Arc<Stored<Settings>>) -> MockSlowSettings {
    let mut settings = MockSlowSettings::default();
    let reading = stored.clone();
    settings.expect_get().times(2).returning(move || {
        let read = reading.lock().unwrap().clone();
        Box::pin(async move {
            tokio::task::yield_now().await;
            Ok(read)
        })
    });
    let writing = stored.clone();
    settings.expect_save().times(2).returning(move |settings| {
        *writing.lock().unwrap() = settings.clone();
        Box::pin(std::future::ready(Ok(())))
    });
    settings
}

/// What the user had changed before.
fn saved() -> Settings {
    Settings {
        worktree_per_agent: false,
        hidden_models: vec!["openai/gpt-6".into()],
        ..Settings::default()
    }
}

/// With `saved` stored.
fn repository() -> MockSettingsRepository {
    let mut settings = MockSettingsRepository::default();
    settings.expect_get().times(1).returning(|| Ok(saved()));
    settings
}

async fn update(
    settings: Arc<dyn SettingsRepository>,
    patch: SettingsPatch,
) -> Result<Settings, DomainError> {
    let use_case = UpdateSettingsUseCase::new(UpdateSettingsUseCaseDeps { settings });
    let response = use_case.execute(UpdateSettingsUseCaseRequest { patch }).await?;
    Ok(response.settings)
}

#[tokio::test]
async fn only_what_is_sent_changes_and_is_stored_clean() {
    let expected = Settings {
        profile_name: Some("Ada".into()),
        theme: Theme::Light,
        ..saved()
    };
    let mut settings = repository();
    settings
        .expect_save()
        .with(eq(expected.clone()))
        .times(1)
        .returning(|_| Ok(()));
    let patch = SettingsPatch {
        profile_name: Change::Set("  Ada ".into()),
        theme: Some(Theme::Light),
        ..SettingsPatch::default()
    };

    let updated = update(Arc::new(settings), patch).await;

    assert_eq!(updated, Ok(expected));
}

#[tokio::test]
async fn two_updates_at_once_keep_what_each_other_changed() {
    let stored = Arc::new(Stored::new(Settings::default()));
    let use_case = UpdateSettingsUseCase::new(UpdateSettingsUseCaseDeps {
        settings: Arc::new(slow_settings(&stored)),
    });
    let no_worktrees = SettingsPatch {
        worktree_per_agent: Some(false),
        ..SettingsPatch::default()
    };
    let hidden_models = SettingsPatch {
        hidden_models: Some(vec!["openai/gpt-6".into()]),
        ..SettingsPatch::default()
    };

    let (first, second) = tokio::join!(
        use_case.execute(UpdateSettingsUseCaseRequest { patch: no_worktrees }),
        use_case.execute(UpdateSettingsUseCaseRequest { patch: hidden_models }),
    );

    first.unwrap();
    second.unwrap();
    assert_eq!(*stored.lock().unwrap(), saved());
}

#[tokio::test]
async fn invalid_settings_are_not_stored() {
    let patch = SettingsPatch {
        max_parallel_agents: Some(99),
        ..SettingsPatch::default()
    };

    let error = update(Arc::new(repository()), patch).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("max_parallel_agents"), "{error}");
}
