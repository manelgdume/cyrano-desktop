use super::*;
use crate::response::GetPluginServiceResponse;
use crate::services::{MockGetPluginService, MockStopPluginServerService};
use cyrano_domain::entities::{Plugin, PluginId};
use cyrano_domain::exceptions::{PluginError, StorageError};
use cyrano_domain::ports::MockEmitEvent;
use cyrano_domain::repositories::MockPluginRepository;
use cyrano_domain::value_objects::{McpTransport, PluginSpec};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const PLUGIN: PluginId = PluginId(Uuid::from_u128(1));

#[derive(Default)]
struct Mocks {
    get_plugin: MockGetPluginService,
    plugins: MockPluginRepository,
    stop: MockStopPluginServerService,
    events: MockEmitEvent,
}

impl Mocks {
    /// `PLUGIN` is on or off.
    fn with_plugin(enabled: bool) -> Self {
        let mut mocks = Self::default();
        mocks
            .get_plugin
            .expect_execute()
            .withf(|request| request.id == PLUGIN)
            .times(1)
            .returning(move |_| {
                let plugin = plugin(enabled);
                Ok(GetPluginServiceResponse { plugin })
            });
        mocks
    }

    fn expect_announced(&mut self) {
        self.events
            .expect_execute()
            .with(eq(DomainEvent::PluginsUpdated))
            .times(1)
            .return_const(());
    }

    async fn toggle(self, enabled: bool) -> Result<(), DomainError> {
        let use_case = TogglePluginUseCase::new(TogglePluginUseCaseDeps {
            get_plugin: Arc::new(self.get_plugin),
            plugins: Arc::new(self.plugins),
            stop: Arc::new(self.stop),
            events: Arc::new(self.events),
        });
        let request = TogglePluginUseCaseRequest { id: PLUGIN, enabled };
        use_case.execute(request).await
    }
}

fn plugin(enabled: bool) -> Plugin {
    let transport = McpTransport::Http {
        url: "https://mcp.example.com".into(),
        headers: vec![],
        secrets: vec![],
    };
    let spec = PluginSpec::Mcp { transport };
    Plugin {
        enabled,
        ..Plugin::new(PLUGIN, "GitHub", "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap()
    }
}

#[tokio::test]
async fn it_is_saved_as_asked_and_turning_it_off_stops_its_server() {
    for (before, asked) in [(true, false), (false, true), (true, true)] {
        let mut mocks = Mocks::with_plugin(before);
        mocks
            .plugins
            .expect_save()
            .with(eq(plugin(asked)))
            .times(1)
            .returning(|_| Ok(()));
        mocks
            .stop
            .expect_execute()
            .withf(|request| request.id == PLUGIN)
            .times(usize::from(!asked))
            .return_const(());
        mocks.expect_announced();

        let result = mocks.toggle(asked).await;

        assert_eq!(result, Ok(()), "{before}, asked {asked}");
    }
}

#[tokio::test]
async fn a_change_that_is_not_saved_leaves_the_server_running() {
    let mut mocks = Mocks::with_plugin(true);
    mocks
        .plugins
        .expect_save()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));

    let error = mocks.toggle(false).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

#[tokio::test]
async fn a_plugin_that_is_not_installed_is_not_found() {
    let mut mocks = Mocks::default();
    mocks
        .get_plugin
        .expect_execute()
        .times(1)
        .returning(|request| Err(PluginError::NotFound(request.id.to_string()).into()));

    let error = mocks.toggle(true).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}
