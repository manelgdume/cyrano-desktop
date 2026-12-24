use super::*;
use cyrano_domain::entities::{LocalServer, ServerProbe, Settings};
use cyrano_domain::ports::MockProbeLocalServer;
use cyrano_domain::repositories::{MockCachedModelsRepository, MockSettingsRepository};

/// The first is on and the second is off.
fn servers() -> Vec<LocalServer> {
    let mut servers = LocalServer::defaults();
    servers[1].enabled = false;
    servers
}

fn found(server: &LocalServer, reachable: bool) -> ServerProbe {
    ServerProbe {
        id: server.id.clone(),
        base_url: server.base_url.clone(),
        reachable,
        models: vec![],
        error: None,
    }
}

/// One that is off is looked for too: the user may want to turn it on.
#[tokio::test]
async fn every_known_server_is_probed_and_the_models_are_listed_again() {
    let expected = vec![found(&servers()[0], false), found(&servers()[1], true)];
    let mut settings = MockSettingsRepository::default();
    settings.expect_get().times(1).returning(|| {
        Ok(Settings {
            local_servers: servers(),
            ..Settings::default()
        })
    });
    let mut probe = MockProbeLocalServer::default();
    for server in expected.clone() {
        let asked = server.clone();
        probe
            .expect_execute()
            .withf(move |input| input.id == asked.id && input.base_url == asked.base_url)
            .times(1)
            .return_const(server);
    }
    let mut cached = MockCachedModelsRepository::default();
    cached.expect_delete().times(1).returning(|| Ok(()));
    let use_case = ScanLocalServersUseCase::new(ScanLocalServersUseCaseDeps {
        probe: Arc::new(probe),
        settings: Arc::new(settings),
        cached: Arc::new(cached),
    });

    let response = use_case.execute().await;

    assert_eq!(response.map(|scan| scan.servers), Ok(expected));
}
