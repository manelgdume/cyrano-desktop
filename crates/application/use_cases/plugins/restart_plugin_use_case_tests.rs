use super::*;
use crate::response::{GetPluginServiceResponse, RestartPluginServerServiceResponse};
use crate::services::{MockGetPluginService, MockRestartPluginServerService};
use cyrano_domain::entities::{Plugin, PluginId, ServerState};
use cyrano_domain::exceptions::PluginError;
use cyrano_domain::value_objects::{McpTransport, PluginSpec};
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

const PLUGIN: PluginId = PluginId(Uuid::from_u128(1));

fn plugin() -> Plugin {
    let transport = McpTransport::Http {
        url: "https://mcp.example.com".into(),
        headers: vec![],
        secrets: vec![],
    };
    let spec = PluginSpec::Mcp { transport };
    Plugin::new(PLUGIN, "GitHub", "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap()
}

/// Restarts `PLUGIN`, which is installed or not.
async fn run(
    found: Result<Plugin, DomainError>,
    restart: MockRestartPluginServerService,
) -> Result<(), DomainError> {
    let mut get_plugin = MockGetPluginService::default();
    get_plugin
        .expect_execute()
        .withf(|request| request.id == PLUGIN)
        .times(1)
        .returning(move |_| {
            let plugin = found.clone()?;
            Ok(GetPluginServiceResponse { plugin })
        });
    let use_case = RestartPluginUseCase::new(RestartPluginUseCaseDeps {
        get_plugin: Arc::new(get_plugin),
        restart: Arc::new(restart),
    });
    use_case.execute(RestartPluginUseCaseRequest { id: PLUGIN }).await
}

/// If it fails again, its state says so.
#[tokio::test]
async fn its_server_starts_again() {
    let mut restart = MockRestartPluginServerService::default();
    restart
        .expect_execute()
        .withf(|request| *request.plugin == plugin())
        .times(1)
        .returning(|_| RestartPluginServerServiceResponse {
            state: ServerState {
                error: Some("offline".into()),
                ..ServerState::default()
            },
        });

    let result = run(Ok(plugin()), restart).await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn a_plugin_that_is_not_installed_is_not_found() {
    let not_found = DomainError::from(PluginError::NotFound(PLUGIN.to_string()));

    let error = run(Err(not_found), MockRestartPluginServerService::default())
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}
