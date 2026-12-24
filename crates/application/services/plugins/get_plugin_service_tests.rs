use super::*;
use cyrano_domain::entities::{Plugin, PluginId};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::repositories::MockPluginRepository;
use cyrano_domain::value_objects::PluginSpec;
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

fn plugin(id: u128) -> Plugin {
    let spec = PluginSpec::always_skill("Be brief.");
    let id = PluginId(Uuid::from_u128(id));
    Plugin::new(id, "Brief", "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap()
}

/// Looks for the plugin with the id 2 among these.
async fn get(installed: StorageResult<Vec<Plugin>>) -> Result<Plugin, DomainError> {
    let mut plugins = MockPluginRepository::default();
    plugins.expect_list().times(1).return_once(|| installed);
    let service = GetPluginService::new(GetPluginServiceDeps {
        plugins: Arc::new(plugins),
    });
    let request = GetPluginServiceRequest { id: plugin(2).id };
    Ok(service.execute(request).await?.plugin)
}

#[tokio::test]
async fn it_is_found_by_its_id_among_the_installed_ones() {
    let found = get(Ok(vec![plugin(1), plugin(2), plugin(3)])).await;

    assert_eq!(found, Ok(plugin(2)));
}

#[tokio::test]
async fn one_that_is_not_installed_is_not_found() {
    let error = get(Ok(vec![plugin(1)])).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}

#[tokio::test]
async fn a_storage_failure_is_passed_on() {
    let error = get(Err(StorageError::unavailable("disk full")))
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
