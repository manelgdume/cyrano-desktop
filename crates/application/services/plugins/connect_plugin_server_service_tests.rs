use super::*;
use cyrano_domain::entities::ToolSpec;
use cyrano_domain::exceptions::{PluginError, SecretError, StorageError};
use cyrano_domain::ports::{MockConnectMcpServer, MockEmitEvent};
use cyrano_domain::repositories::{MockPluginServerRepository, MockSecretRepository};
use mockall::predicate::eq;
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

const PLUGIN: PluginId = PluginId(Uuid::from_u128(1));

#[derive(Default)]
struct Mocks {
    connect: MockConnectMcpServer,
    events: MockEmitEvent,
    servers: MockPluginServerRepository,
    secrets: MockSecretRepository,
}

impl Mocks {
    /// With this state kept for the server.
    fn with_state(state: Option<ServerState>) -> Self {
        let mut mocks = Self::default();
        mocks
            .servers
            .expect_get()
            .with(eq(PLUGIN))
            .times(1)
            .returning(move |_| Ok(state.clone().map(server)));
        mocks
    }

    /// The keychain has the server's token.
    fn expect_token(&mut self) {
        self.secrets
            .expect_get()
            .withf(|key| key == plugin().secret_key("TOKEN"))
            .times(1)
            .returning(|_| Ok(Some("s3cret".into())));
    }

    /// The server starts, with one tool.
    fn expect_started(&mut self) {
        self.connect
            .expect_execute()
            .withf(|input| {
                input.id == PLUGIN && *input.transport == transport(&[("PORT", "1"), ("TOKEN", "s3cret")])
            })
            .times(1)
            .returning(|_| Ok(vec![search_tool()]));
    }

    /// The state is kept and the UI told.
    fn expect_kept(&mut self, state: ServerState) {
        self.servers
            .expect_save()
            .with(eq(server(state)))
            .times(1)
            .returning(|_| Ok(()));
        self.expect_announced();
    }

    fn expect_announced(&mut self) {
        self.events
            .expect_execute()
            .with(eq(DomainEvent::PluginsUpdated))
            .times(1)
            .return_const(());
    }

    async fn connect(self, plugin: &Plugin) -> ServerState {
        let service = ConnectPluginServerService::new(ConnectPluginServerServiceDeps {
            connect: Arc::new(self.connect),
            events: Arc::new(self.events),
            servers: Arc::new(self.servers),
            secrets: Arc::new(self.secrets),
        });
        service
            .execute(ConnectPluginServerServiceRequest { plugin })
            .await
            .state
    }
}

/// The server's command line, with this environment.
fn transport(env: &[(&str, &str)]) -> McpTransport {
    McpTransport::Stdio {
        command: "npx".into(),
        args: Vec::new(),
        env: env
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
        secrets: vec!["TOKEN".into()],
    }
}

fn plugin_of(spec: PluginSpec) -> Plugin {
    Plugin::new(PLUGIN, "GitHub", "", spec, None, OffsetDateTime::UNIX_EPOCH).unwrap()
}

/// An MCP server.
fn plugin() -> Plugin {
    let transport = transport(&[("PORT", "1")]);
    plugin_of(PluginSpec::Mcp { transport })
}

fn search_tool() -> ToolSpec {
    ToolSpec {
        name: "search".into(),
        description: String::new(),
        input_schema: json!({}),
    }
}

/// The server of `PLUGIN`, in this state.
fn server(state: ServerState) -> PluginServer {
    PluginServer {
        plugin_id: PLUGIN,
        state,
    }
}

fn connected() -> ServerState {
    ServerState {
        connected: true,
        tools: vec![search_tool()],
        error: None,
    }
}

fn failed(error: &str) -> ServerState {
    ServerState {
        error: Some(error.into()),
        ..ServerState::default()
    }
}

#[tokio::test]
async fn the_server_starts_with_its_secrets_and_its_tools_are_kept() {
    for before in [None, Some(ServerState::default())] {
        let mut mocks = Mocks::with_state(before.clone());
        mocks.expect_token();
        mocks.expect_started();
        mocks.expect_kept(connected());

        let state = mocks.connect(&plugin()).await;

        assert_eq!(state, connected(), "{before:?}");
    }
}

#[tokio::test]
async fn a_plugin_without_a_server_connects_to_nothing() {
    let skill = plugin_of(PluginSpec::always_skill("Be brief."));

    let state = Mocks::default().connect(&skill).await;

    assert_eq!(state, ServerState::default());
}

#[tokio::test]
async fn a_server_that_connected_or_failed_is_not_started_again() {
    for before in [connected(), failed("npx not found")] {
        let mocks = Mocks::with_state(Some(before.clone()));

        let state = mocks.connect(&plugin()).await;

        assert_eq!(state, before);
    }
}

#[tokio::test]
async fn a_server_without_its_secrets_does_not_start_and_says_why() {
    for (secret, reason) in [
        (
            Ok(None),
            "TOKEN is not in the keychain. Reinstall the plugin to set it.",
        ),
        (
            Err(SecretError::unavailable("it is locked")),
            "secrets failed: it is locked",
        ),
    ] {
        let mut mocks = Mocks::with_state(None);
        mocks.secrets.expect_get().times(1).return_const(secret);
        mocks.expect_kept(failed(reason));

        let state = mocks.connect(&plugin()).await;

        assert_eq!(state, failed(reason));
    }
}

#[tokio::test]
async fn a_failure_to_start_is_kept_as_the_servers_error() {
    let mut mocks = Mocks::with_state(None);
    mocks.expect_token();
    mocks
        .connect
        .expect_execute()
        .times(1)
        .returning(|_| Err(PluginError::server_failed("npx not found")));
    mocks.expect_kept(failed("npx not found"));

    let state = mocks.connect(&plugin()).await;

    assert_eq!(state, failed("npx not found"));
}

/// It only means that the server may be started again.
#[tokio::test]
async fn a_state_that_can_not_be_read_nor_kept_does_not_stop_the_server() {
    let mut mocks = Mocks::default();
    mocks
        .servers
        .expect_get()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("no states")));
    mocks.expect_token();
    mocks.expect_started();
    mocks
        .servers
        .expect_save()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("no states")));
    mocks.expect_announced();

    let state = mocks.connect(&plugin()).await;

    assert_eq!(state, connected());
}
