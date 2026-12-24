use super::*;
use crate::response::RestartPluginServerServiceResponse;
use crate::services::{MockCheckSkillNameService, MockRestartPluginServerService};
use cyrano_domain::exceptions::{SecretError, StorageError};
use cyrano_domain::ports::{MockCurrentTime, MockEmitEvent, MockGenerateId};
use cyrano_domain::repositories::{MockPluginRepository, MockSecretRepository};
use cyrano_domain::value_objects::{McpTransport, PluginSpec};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use time::OffsetDateTime;
use uuid::Uuid;

const NEW: PluginId = PluginId(Uuid::from_u128(1));

#[derive(Default)]
struct Mocks {
    check_skill_name: MockCheckSkillNameService,
    plugins: MockPluginRepository,
    restart: MockRestartPluginServerService,
    secrets: MockSecretRepository,
    events: MockEmitEvent,
    order: Sequence,
}

impl Mocks {
    /// Whether another skill has the name.
    fn expect_name_checked(&mut self, result: Result<(), DomainError>) {
        self.check_skill_name
            .expect_execute()
            .withf(|request| (request.name, request.id) == ("GitHub", NEW))
            .times(1)
            .in_sequence(&mut self.order)
            .return_const(result);
    }

    /// The next secret kept.
    fn expect_secret_kept(&mut self, name: &'static str, value: &'static str) {
        self.secrets
            .expect_save()
            .withf(move |key, kept| key == format!("plugin:{NEW}:{name}") && kept == value)
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|_, _| Ok(()));
    }

    /// None of them stays in the keychain.
    fn expect_secrets_deleted(&mut self) {
        for name in ["TOKEN", "KEY"] {
            self.secrets
                .expect_delete()
                .withf(move |key| key == format!("plugin:{NEW}:{name}"))
                .times(1)
                .returning(|_| Err(SecretError::unavailable("no such secret")));
        }
    }

    /// Then the plugin is saved.
    fn expect_saved(&mut self, plugin: &Plugin) {
        self.plugins
            .expect_save()
            .with(eq(plugin.clone()))
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|_| Ok(()));
    }

    /// Then its server starts, which ends like this.
    fn expect_started(&mut self, plugin: Plugin, state: ServerState) {
        self.restart
            .expect_execute()
            .withf(move |request| *request.plugin == plugin)
            .times(1)
            .in_sequence(&mut self.order)
            .returning(move |_| {
                let state = state.clone();
                RestartPluginServerServiceResponse { state }
            });
    }

    /// And then it is announced.
    fn expect_announced(&mut self) {
        self.events
            .expect_execute()
            .with(eq(DomainEvent::PluginsUpdated))
            .times(1)
            .in_sequence(&mut self.order)
            .return_const(());
    }

    async fn install(self, spec: PluginSpec, secrets: &[(&str, &str)]) -> Result<PluginStatus, DomainError> {
        let mut ids = MockGenerateId::default();
        ids.expect_execute().return_const(NEW.0);
        let mut clock = MockCurrentTime::default();
        clock.expect_execute().return_const(OffsetDateTime::UNIX_EPOCH);
        let use_case = InstallPluginUseCase::new(InstallPluginUseCaseDeps {
            check_skill_name: Arc::new(self.check_skill_name),
            plugins: Arc::new(self.plugins),
            restart: Arc::new(self.restart),
            secrets: Arc::new(self.secrets),
            events: Arc::new(self.events),
            ids: Arc::new(ids),
            clock: Arc::new(clock),
        });
        let request = InstallPluginUseCaseRequest {
            name: " GitHub ".into(),
            description: "Issues".into(),
            spec,
            source: Some("github".into()),
            secrets: secrets
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
        };
        Ok(use_case.execute(request).await?.plugin)
    }
}

fn skill() -> PluginSpec {
    PluginSpec::always_skill("Be brief.")
}

/// An MCP server that needs a `TOKEN` and a `KEY`.
fn server() -> PluginSpec {
    let transport = McpTransport::Stdio {
        command: "npx".into(),
        args: vec!["server-github".into()],
        env: vec![],
        secrets: vec!["TOKEN".into(), "KEY".into()],
    };
    PluginSpec::Mcp { transport }
}

fn plugin(spec: PluginSpec) -> Plugin {
    let source = Some("github".into());
    let now = OffsetDateTime::UNIX_EPOCH;
    Plugin::new(NEW, "GitHub", "Issues", spec, source, now).unwrap()
}

/// With its server in this state.
fn installed(plugin: Plugin, server: Option<ServerState>) -> PluginStatus {
    PluginStatus { plugin, server }
}

#[tokio::test]
async fn a_skill_is_installed_and_announced_without_a_server() {
    let mut mocks = Mocks::default();
    mocks.expect_name_checked(Ok(()));
    mocks.expect_saved(&plugin(skill()));
    mocks.expect_announced();

    let status = mocks.install(skill(), &[]).await;

    assert_eq!(status, Ok(installed(plugin(skill()), None)));
}

#[tokio::test]
async fn a_skill_with_the_name_of_another_is_refused() {
    let mut mocks = Mocks::default();
    mocks.expect_name_checked(Err(DomainError::new(ErrorKind::InvalidInput, "taken")));

    let error = mocks.install(skill(), &[]).await.unwrap_err();

    assert_eq!(error.message, "taken");
}

/// One that does not start is installed too, with its error, and can be tried again.
#[tokio::test]
async fn a_server_starts_once_its_secrets_are_in_the_keychain() {
    let connected = ServerState {
        connected: true,
        ..ServerState::default()
    };
    let failed = ServerState {
        error: Some("npx not found".into()),
        ..ServerState::default()
    };
    for state in [connected, failed] {
        let mut mocks = Mocks::default();
        mocks.expect_secret_kept("TOKEN", "s3cret");
        mocks.expect_secret_kept("KEY", "k3y");
        mocks.expect_saved(&plugin(server()));
        mocks.expect_started(plugin(server()), state.clone());
        mocks.expect_announced();

        let status = mocks
            .install(server(), &[("KEY", "k3y"), ("TOKEN", " s3cret ")])
            .await;

        assert_eq!(status, Ok(installed(plugin(server()), Some(state))));
    }
}

/// None is kept, not even the ones that are right.
#[tokio::test]
async fn the_secrets_given_must_be_the_ones_the_server_names() {
    for (secrets, reason) in [
        (vec![], "TOKEN needs a value"),
        (vec![("TOKEN", "s3cret"), ("KEY", "  ")], "KEY needs a value"),
        (
            vec![("TOKEN", "s3cret"), ("KEY", "k3y"), ("EXTRA", "x")],
            "EXTRA is not a secret of this server",
        ),
    ] {
        let error = Mocks::default().install(server(), &secrets).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{secrets:?}");
        assert!(error.message.contains(reason), "{error}");
    }
}

#[tokio::test]
async fn a_plugin_that_breaks_a_rule_is_refused_before_its_secrets_are_kept() {
    let transport = McpTransport::Http {
        url: "ftp://github".into(),
        headers: vec![],
        secrets: vec!["TOKEN".into()],
    };
    let spec = PluginSpec::Mcp { transport };

    let error = Mocks::default()
        .install(spec, &[("TOKEN", "s3cret")])
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("plugin.url"), "{error}");
}

#[tokio::test]
async fn without_its_secrets_a_server_is_not_installed() {
    let mut mocks = Mocks::default();
    mocks.expect_secret_kept("TOKEN", "s3cret");
    mocks
        .secrets
        .expect_save()
        .times(1)
        .returning(|_, _| Err(SecretError::unavailable("the keychain is locked")));
    mocks.expect_secrets_deleted();

    let error = mocks
        .install(server(), &[("TOKEN", "s3cret"), ("KEY", "k3y")])
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("the keychain is locked"), "{error}");
}

#[tokio::test]
async fn a_plugin_that_is_not_saved_leaves_no_secrets_and_is_not_started_nor_announced() {
    let mut mocks = Mocks::default();
    mocks.secrets.expect_save().returning(|_, _| Ok(()));
    mocks
        .plugins
        .expect_save()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));
    mocks.expect_secrets_deleted();

    let error = mocks
        .install(server(), &[("TOKEN", "s3cret"), ("KEY", "k3y")])
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("disk full"), "{error}");
}
