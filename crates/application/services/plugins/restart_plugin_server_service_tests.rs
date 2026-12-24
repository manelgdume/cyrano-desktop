use super::*;
use crate::response::ConnectPluginServerServiceResponse;
use crate::services::{MockConnectPluginServerService, MockStopPluginServerService};
use cyrano_domain::entities::{Plugin, PluginId, ServerState};
use cyrano_domain::value_objects::{McpTransport, PluginSpec};
use mockall::Sequence;
use time::OffsetDateTime;
use uuid::Uuid;

fn plugin() -> Plugin {
    let transport = McpTransport::Http {
        url: "https://mcp.example.com".into(),
        headers: Vec::new(),
        secrets: Vec::new(),
    };
    let id = PluginId(Uuid::from_u128(1));
    let spec = PluginSpec::Mcp { transport };
    Plugin::new(id, "GitHub", "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap()
}

/// Connecting alone keeps to the state it finds.
#[tokio::test]
async fn the_server_is_stopped_and_then_started() {
    let connected = ServerState {
        connected: true,
        ..ServerState::default()
    };
    let state = connected.clone();
    let mut order = Sequence::new();
    let mut stop = MockStopPluginServerService::default();
    stop.expect_execute()
        .withf(|request| request.id == plugin().id)
        .times(1)
        .in_sequence(&mut order)
        .return_const(());
    let mut connect = MockConnectPluginServerService::default();
    connect
        .expect_execute()
        .withf(|request| *request.plugin == plugin())
        .times(1)
        .in_sequence(&mut order)
        .return_once(|_| ConnectPluginServerServiceResponse { state });
    let service = RestartPluginServerService::new(RestartPluginServerServiceDeps {
        stop: Arc::new(stop),
        connect: Arc::new(connect),
    });

    let request = RestartPluginServerServiceRequest { plugin: &plugin() };
    let response = service.execute(request).await;

    assert_eq!(response.state, connected);
}
