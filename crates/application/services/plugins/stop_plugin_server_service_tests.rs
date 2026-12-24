use super::*;
use cyrano_domain::entities::PluginId;
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::ports::{MockDisconnectMcpServer, MockEmitEvent};
use cyrano_domain::repositories::{MockMcpToolRouteRepository, MockPluginServerRepository};
use mockall::predicate::eq;
use uuid::Uuid;

const PLUGIN: PluginId = PluginId(Uuid::from_u128(1));

/// Stops the server of `PLUGIN`, whose state goes like this. Its tools are always forgotten.
async fn stop(removed: StorageResult<bool>, disconnect: MockDisconnectMcpServer, events: MockEmitEvent) {
    let mut servers = MockPluginServerRepository::default();
    servers
        .expect_delete()
        .with(eq(PLUGIN))
        .times(1)
        .return_const(removed);
    let mut routes = MockMcpToolRouteRepository::default();
    routes
        .expect_delete_by_plugin()
        .with(eq(PLUGIN))
        .times(1)
        .returning(|_| Ok(()));
    let service = StopPluginServerService::new(StopPluginServerServiceDeps {
        disconnect: Arc::new(disconnect),
        events: Arc::new(events),
        servers: Arc::new(servers),
        routes: Arc::new(routes),
    });
    service
        .execute(StopPluginServerServiceRequest { id: PLUGIN })
        .await;
}

#[tokio::test]
async fn a_known_server_is_disconnected_and_announced() {
    let mut disconnect = MockDisconnectMcpServer::default();
    disconnect
        .expect_execute()
        .with(eq(PLUGIN))
        .times(1)
        .return_const(());
    let mut events = MockEmitEvent::default();
    events
        .expect_execute()
        .with(eq(DomainEvent::PluginsUpdated))
        .times(1)
        .return_const(());

    stop(Ok(true), disconnect, events).await;
}

#[tokio::test]
async fn without_a_known_server_there_is_nothing_to_stop_nor_announce() {
    for removed in [Ok(false), Err(StorageError::unavailable("no states"))] {
        stop(
            removed,
            MockDisconnectMcpServer::default(),
            MockEmitEvent::default(),
        )
        .await;
    }
}
