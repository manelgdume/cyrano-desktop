//! Where the app keeps what it knows.

use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::{
    AgentRunRepository, AttachmentRepository, CachedModelsRepository, McpToolRouteRepository,
    MessageRepository, PermissionRuleRepository, PluginRepository, PluginServerRepository,
    PriceListRepository, ProjectRepository, SecretRepository, SessionRepository, SettingsRepository,
    TerminalRepository, ToolCallRepository, UsageRepository,
};
use cyrano_infrastructure::clients::sqlite::SqliteClient;
use cyrano_infrastructure::repositories::agents::{SqliteAgentRunRepository, SqliteAgentRunRepositoryDeps};
use cyrano_infrastructure::repositories::permissions::{
    SqlitePermissionRuleRepository, SqlitePermissionRuleRepositoryDeps,
};
use cyrano_infrastructure::repositories::plugins::{
    InMemoryMcpToolRouteRepository, InMemoryPluginServerRepository, SqlitePluginRepository,
    SqlitePluginRepositoryDeps,
};
use cyrano_infrastructure::repositories::projects::{SqliteProjectRepository, SqliteProjectRepositoryDeps};
use cyrano_infrastructure::repositories::providers::InMemoryCachedModelsRepository;
use cyrano_infrastructure::repositories::secrets::{InMemorySecretRepository, KeyringSecretRepository};
use cyrano_infrastructure::repositories::sessions::{
    FileAttachmentRepository, FileAttachmentRepositoryDeps, SqliteMessageRepository,
    SqliteMessageRepositoryDeps, SqliteSessionRepository, SqliteSessionRepositoryDeps,
    SqliteToolCallRepository, SqliteToolCallRepositoryDeps,
};
use cyrano_infrastructure::repositories::settings::{SqliteSettingsRepository, SqliteSettingsRepositoryDeps};
use cyrano_infrastructure::repositories::terminals::{
    SqliteTerminalRepository, SqliteTerminalRepositoryDeps,
};
use cyrano_infrastructure::repositories::usage::{
    SqlitePriceListRepository, SqlitePriceListRepositoryDeps, SqliteUsageRepository,
    SqliteUsageRepositoryDeps,
};
use std::path::Path;
use std::sync::Arc;

pub(super) struct Repositories {
    pub projects: Arc<dyn ProjectRepository>,
    pub sessions: Arc<dyn SessionRepository>,
    pub settings: Arc<dyn SettingsRepository>,
    pub messages: Arc<dyn MessageRepository>,
    pub attachments: Arc<dyn AttachmentRepository>,
    pub runs: Arc<dyn AgentRunRepository>,
    pub tool_calls: Arc<dyn ToolCallRepository>,
    pub terminals: Arc<dyn TerminalRepository>,
    pub rules: Arc<dyn PermissionRuleRepository>,
    pub plugins: Arc<dyn PluginRepository>,
    pub plugin_servers: Arc<dyn PluginServerRepository>,
    pub routes: Arc<dyn McpToolRouteRepository>,
    pub cached_models: Arc<dyn CachedModelsRepository>,
    pub usage: Arc<dyn UsageRepository>,
    pub price_list: Arc<dyn PriceListRepository>,
    /// API keys and plugin secrets: the OS keychain, or memory for tests and demos.
    pub secrets: Arc<dyn SecretRepository>,
}

impl Repositories {
    /// Everything is in `data_dir`, but for the secrets.
    pub(super) async fn open(data_dir: &Path, secrets_in_memory: bool) -> StorageResult<Self> {
        let database = Arc::new(SqliteClient::open(&data_dir.join("cyrano.db")).await?);
        macro_rules! sqlite {
            ($repository:ident, $deps:ident) => {
                Arc::new($repository::new($deps {
                    database: database.clone(),
                }))
            };
        }
        Ok(Self {
            projects: sqlite!(SqliteProjectRepository, SqliteProjectRepositoryDeps),
            sessions: sqlite!(SqliteSessionRepository, SqliteSessionRepositoryDeps),
            settings: sqlite!(SqliteSettingsRepository, SqliteSettingsRepositoryDeps),
            messages: sqlite!(SqliteMessageRepository, SqliteMessageRepositoryDeps),
            attachments: Arc::new(FileAttachmentRepository::new(FileAttachmentRepositoryDeps {
                folder: data_dir.join("attachments"),
            })),
            runs: sqlite!(SqliteAgentRunRepository, SqliteAgentRunRepositoryDeps),
            tool_calls: sqlite!(SqliteToolCallRepository, SqliteToolCallRepositoryDeps),
            terminals: sqlite!(SqliteTerminalRepository, SqliteTerminalRepositoryDeps),
            rules: sqlite!(SqlitePermissionRuleRepository, SqlitePermissionRuleRepositoryDeps),
            plugins: sqlite!(SqlitePluginRepository, SqlitePluginRepositoryDeps),
            plugin_servers: Arc::new(InMemoryPluginServerRepository::new()),
            routes: Arc::new(InMemoryMcpToolRouteRepository::new()),
            cached_models: Arc::new(InMemoryCachedModelsRepository::new()),
            usage: sqlite!(SqliteUsageRepository, SqliteUsageRepositoryDeps),
            price_list: sqlite!(SqlitePriceListRepository, SqlitePriceListRepositoryDeps),
            secrets: if secrets_in_memory {
                Arc::new(InMemorySecretRepository::new())
            } else {
                Arc::new(KeyringSecretRepository::new())
            },
        })
    }
}
