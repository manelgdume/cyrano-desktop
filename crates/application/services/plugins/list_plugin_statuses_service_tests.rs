use super::*;
use cyrano_domain::entities::PluginServer;
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::repositories::{MockPluginRepository, MockPluginServerRepository};
use cyrano_domain::value_objects::PluginSpec;
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

fn plugin(number: u128, enabled: bool) -> Plugin {
    let spec = PluginSpec::always_skill("Be brief.");
    let id = PluginId(Uuid::from_u128(number));
    Plugin {
        enabled,
        ..Plugin::new(id, "Brief", "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap()
    }
}

fn connected() -> ServerState {
    ServerState {
        connected: true,
        ..ServerState::default()
    }
}

async fn list(
    plugins: MockPluginRepository,
    servers: MockPluginServerRepository,
) -> Result<Vec<PluginStatus>, DomainError> {
    let service = ListPluginStatusesService::new(ListPluginStatusesServiceDeps {
        plugins: Arc::new(plugins),
        servers: Arc::new(servers),
    });
    Ok(service.execute().await?.statuses)
}

#[tokio::test]
async fn every_plugin_is_listed_on_or_off_with_its_server() {
    let mut plugins = MockPluginRepository::default();
    plugins
        .expect_list()
        .times(1)
        .returning(|| Ok(vec![plugin(1, true), plugin(2, false)]));
    let mut servers = MockPluginServerRepository::default();
    servers.expect_list().times(1).returning(|| {
        Ok(vec![PluginServer {
            plugin_id: plugin(1, true).id,
            state: connected(),
        }])
    });

    let statuses = list(plugins, servers).await;

    let expected = vec![
        PluginStatus {
            plugin: plugin(1, true),
            server: Some(connected()),
        },
        PluginStatus {
            plugin: plugin(2, false),
            server: None,
        },
    ];
    assert_eq!(statuses, Ok(expected));
}

#[tokio::test]
async fn plugins_that_can_not_be_read_are_an_error() {
    let mut plugins = MockPluginRepository::default();
    plugins
        .expect_list()
        .times(1)
        .returning(|| Err(StorageError::unavailable("disk full")));

    let error = list(plugins, MockPluginServerRepository::default())
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
