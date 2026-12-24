use super::*;
use crate::response::ListPluginStatusesServiceResponse;
use crate::services::{MockListPluginStatusesService, PluginStatus};
use cyrano_domain::entities::{Plugin, PluginId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::value_objects::PluginSpec;
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

fn status() -> PluginStatus {
    let id = PluginId(Uuid::from_u128(2));
    let spec = PluginSpec::always_skill("Be brief.");
    PluginStatus {
        plugin: Plugin::new(id, "Brief", "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap(),
        server: None,
    }
}

async fn list(statuses: MockListPluginStatusesService) -> Result<Vec<PluginStatus>, DomainError> {
    let use_case = ListPluginsUseCase::new(ListPluginsUseCaseDeps {
        statuses: Arc::new(statuses),
    });
    Ok(use_case.execute().await?.plugins)
}

#[tokio::test]
async fn it_gives_every_plugin_with_its_server() {
    let mut statuses = MockListPluginStatusesService::default();
    statuses.expect_execute().times(1).returning(|| {
        let statuses = vec![status()];
        Ok(ListPluginStatusesServiceResponse { statuses })
    });

    let plugins = list(statuses).await;

    assert_eq!(plugins, Ok(vec![status()]));
}

#[tokio::test]
async fn a_storage_failure_is_passed_on() {
    let mut statuses = MockListPluginStatusesService::default();
    statuses
        .expect_execute()
        .times(1)
        .returning(|| Err(StorageError::unavailable("disk full").into()));

    let error = list(statuses).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
