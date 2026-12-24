use super::*;
use crate::response::GetPluginServiceResponse;
use crate::services::{MockGetPluginService, MockStopPluginServerService};
use cyrano_domain::entities::{Plugin, PluginId};
use cyrano_domain::exceptions::{PluginError, SecretError, StorageError, StorageResult};
use cyrano_domain::ports::{MockDeleteSkillFiles, MockEmitEvent};
use cyrano_domain::repositories::{MockPluginRepository, MockSecretRepository};
use cyrano_domain::value_objects::{McpTransport, PluginSpec};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use time::OffsetDateTime;
use uuid::Uuid;

const PLUGIN: PluginId = PluginId(Uuid::from_u128(1));

#[derive(Default)]
struct Mocks {
    get_plugin: MockGetPluginService,
    plugins: MockPluginRepository,
    stop: MockStopPluginServerService,
    secrets: MockSecretRepository,
    delete_files: MockDeleteSkillFiles,
    events: MockEmitEvent,
    order: Sequence,
}

impl Mocks {
    /// `PLUGIN` is installed.
    fn with_plugin(plugin: Plugin) -> Self {
        let mut mocks = Self::default();
        mocks
            .get_plugin
            .expect_execute()
            .withf(|request| request.id == PLUGIN)
            .times(1)
            .return_once(|_| Ok(GetPluginServiceResponse { plugin }));
        mocks
    }

    /// Its server is stopped and then the plugin is deleted, or not.
    fn expect_deleted(&mut self, deleted: StorageResult<()>) {
        self.stop
            .expect_execute()
            .withf(|request| request.id == PLUGIN)
            .times(1)
            .in_sequence(&mut self.order)
            .return_const(());
        self.plugins
            .expect_delete()
            .with(eq(PLUGIN))
            .times(1)
            .in_sequence(&mut self.order)
            .return_const(deleted);
    }

    async fn uninstall(self) -> Result<(), DomainError> {
        let use_case = UninstallPluginUseCase::new(UninstallPluginUseCaseDeps {
            get_plugin: Arc::new(self.get_plugin),
            plugins: Arc::new(self.plugins),
            stop: Arc::new(self.stop),
            secrets: Arc::new(self.secrets),
            delete_files: Arc::new(self.delete_files),
            events: Arc::new(self.events),
        });
        use_case
            .execute(UninstallPluginUseCaseRequest { id: PLUGIN })
            .await
    }
}

/// An MCP server with two secrets.
fn plugin() -> Plugin {
    let transport = McpTransport::Http {
        url: "https://mcp.example.com".into(),
        headers: vec![],
        secrets: vec!["Authorization".into(), "X-Key".into()],
    };
    let spec = PluginSpec::Mcp { transport };
    Plugin::new(PLUGIN, "GitHub", "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap()
}

/// Secrets that stay in a locked keychain do not keep the plugin.
#[tokio::test]
async fn it_goes_with_its_server_and_its_secrets() {
    let locked = SecretError::unavailable("the keychain is locked");
    for secret_deleted in [Ok(()), Err(locked)] {
        let mut mocks = Mocks::with_plugin(plugin());
        mocks.expect_deleted(Ok(()));
        for name in ["Authorization", "X-Key"] {
            mocks
                .secrets
                .expect_delete()
                .withf(move |key| key == format!("plugin:{PLUGIN}:{name}"))
                .times(1)
                .in_sequence(&mut mocks.order)
                .return_const(secret_deleted.clone());
        }
        mocks
            .events
            .expect_execute()
            .with(eq(DomainEvent::PluginsUpdated))
            .times(1)
            .in_sequence(&mut mocks.order)
            .return_const(());

        let result = mocks.uninstall().await;

        assert_eq!(result, Ok(()), "{secret_deleted:?}");
    }
}

/// Files that can not be deleted do not keep the plugin.
#[tokio::test]
async fn a_skill_goes_with_its_files() {
    let in_use = PluginError::skills_unavailable("the file is in use");
    for files_deleted in [Ok(()), Err(in_use)] {
        let spec = PluginSpec::always_skill("Be brief.");
        let skill = Plugin::new(PLUGIN, "Brief", "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap();
        let mut mocks = Mocks::with_plugin(skill);
        mocks.expect_deleted(Ok(()));
        mocks
            .delete_files
            .expect_execute()
            .with(eq(PLUGIN))
            .times(1)
            .return_const(files_deleted.clone());
        mocks.events.expect_execute().times(1).return_const(());

        let result = mocks.uninstall().await;

        assert_eq!(result, Ok(()), "{files_deleted:?}");
    }
}

/// It is still there to connect again or to uninstall, and both need its secrets.
#[tokio::test]
async fn a_plugin_that_could_not_be_deleted_keeps_its_secrets() {
    let mut mocks = Mocks::with_plugin(plugin());
    mocks.expect_deleted(Err(StorageError::unavailable("disk full")));

    let error = mocks.uninstall().await.unwrap_err();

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

    let error = mocks.uninstall().await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}
