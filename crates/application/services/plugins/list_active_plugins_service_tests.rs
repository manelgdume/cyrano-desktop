use super::*;
use cyrano_domain::entities::{Plugin, PluginId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::repositories::MockPluginRepository;
use cyrano_domain::value_objects::PluginSpec;
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

fn plugin(id: u128, enabled: bool) -> Plugin {
    let spec = PluginSpec::always_skill("Be brief.");
    let id = PluginId(Uuid::from_u128(id));
    Plugin {
        enabled,
        ..Plugin::new(id, "Brief", "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap()
    }
}

async fn list(plugins: MockPluginRepository) -> Result<Vec<Plugin>, DomainError> {
    let service = ListActivePluginsService::new(ListActivePluginsServiceDeps {
        plugins: Arc::new(plugins),
    });
    Ok(service.execute().await?.plugins)
}

#[tokio::test]
async fn only_the_plugins_that_are_on_are_listed() {
    let mut plugins = MockPluginRepository::default();
    plugins
        .expect_list()
        .times(1)
        .returning(|| Ok(vec![plugin(1, true), plugin(2, false), plugin(3, true)]));

    let active = list(plugins).await;

    assert_eq!(active, Ok(vec![plugin(1, true), plugin(3, true)]));
}

#[tokio::test]
async fn plugins_that_can_not_be_read_are_an_error() {
    let mut plugins = MockPluginRepository::default();
    plugins
        .expect_list()
        .times(1)
        .returning(|| Err(StorageError::unavailable("disk full")));

    let error = list(plugins).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
