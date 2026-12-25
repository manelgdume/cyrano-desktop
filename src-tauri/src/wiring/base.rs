//! Adapters and lookups every feature shares.

use super::git::GitAdapters;
use super::repositories::Repositories;
use cyrano_application::services::{
    GetProjectService, GetProjectServiceDeps, GetSessionService, GetSessionServiceDeps,
    StoreAttachmentsService, StoreAttachmentsServiceDeps, UpdateSessionService, UpdateSessionServiceDeps,
};
use cyrano_domain::ports::{CurrentTime, EmitEvent, GenerateId, RunProcess, WaitFor};
use cyrano_infrastructure::adapters::agents::InMemoryAgentRunsAdapter;
use cyrano_infrastructure::adapters::permissions::InMemoryPermissionRequestsAdapter;
use cyrano_infrastructure::adapters::plugins::McpServersAdapter;
use cyrano_infrastructure::adapters::process::{BackgroundCommandsAdapter, ShellProcessesAdapter};
use cyrano_infrastructure::adapters::providers::{HttpLlmProvidersAdapter, HttpLlmProvidersAdapterDeps};
use cyrano_infrastructure::adapters::system::{
    SystemClockAdapter, TauriEventsAdapter, TauriEventsAdapterDeps, UuidIdsAdapter,
};
use cyrano_infrastructure::adapters::terminals::{PtyShellsAdapter, PtyShellsAdapterDeps};
use cyrano_infrastructure::adapters::workspace::{FsFilesAdapter, OfficeTextsAdapter};
use cyrano_infrastructure::clients::llm::LlmClientFactory;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::{AppHandle, Runtime};

pub(super) struct Core {
    pub data_dir: PathBuf,

    pub repositories: Repositories,

    pub get_project: Arc<GetProjectService>,
    pub get_session: Arc<GetSessionService>,
    pub update_session: Arc<UpdateSessionService>,
    pub store_attachments: Arc<StoreAttachmentsService>,

    pub files: Arc<FsFilesAdapter>,
    pub office_text: Arc<OfficeTextsAdapter>,
    pub process: Arc<dyn RunProcess>,
    pub background: Arc<BackgroundCommandsAdapter>,
    pub git: GitAdapters,
    pub llm: Arc<HttpLlmProvidersAdapter>,
    pub mcp: Arc<McpServersAdapter>,
    pub runs: Arc<InMemoryAgentRunsAdapter>,
    pub permissions: Arc<InMemoryPermissionRequestsAdapter>,
    pub shells: Arc<PtyShellsAdapter>,
    pub events: Arc<dyn EmitEvent>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
    pub wait_for: Arc<dyn WaitFor>,
}

impl Core {
    pub(super) async fn new<R: Runtime>(
        app: &AppHandle<R>,
        data_dir: &Path,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let secrets_in_memory = std::env::var("CYRANO_SECRETS").is_ok_and(|place| place == "memory");
        let repositories = Repositories::open(data_dir, secrets_in_memory).await?;
        let events: Arc<dyn EmitEvent> = Arc::new(TauriEventsAdapter::new(TauriEventsAdapterDeps {
            app: app.clone(),
        }));
        let clock: Arc<dyn CurrentTime> = Arc::new(SystemClockAdapter::new());
        let ids: Arc<dyn GenerateId> = Arc::new(UuidIdsAdapter::new());
        let office_text = Arc::new(OfficeTextsAdapter::new());
        Ok(Self {
            data_dir: data_dir.to_path_buf(),
            get_project: Arc::new(GetProjectService::new(GetProjectServiceDeps {
                projects: repositories.projects.clone(),
            })),
            get_session: Arc::new(GetSessionService::new(GetSessionServiceDeps {
                sessions: repositories.sessions.clone(),
            })),
            update_session: Arc::new(UpdateSessionService::new(UpdateSessionServiceDeps {
                sessions: repositories.sessions.clone(),
                events: events.clone(),
                clock: clock.clone(),
            })),
            store_attachments: Arc::new(StoreAttachmentsService::new(StoreAttachmentsServiceDeps {
                attachments: repositories.attachments.clone(),
                extract_text: office_text.clone(),
                ids: ids.clone(),
            })),
            files: Arc::new(FsFilesAdapter::new()),
            office_text,
            process: Arc::new(ShellProcessesAdapter::new()),
            background: Arc::new(BackgroundCommandsAdapter::new()),
            git: GitAdapters::new(),
            llm: Arc::new(HttpLlmProvidersAdapter::new(HttpLlmProvidersAdapterDeps {
                clients: Arc::new(LlmClientFactory::new()),
            })),
            mcp: Arc::new(McpServersAdapter::new()),
            runs: Arc::new(InMemoryAgentRunsAdapter::new()),
            permissions: Arc::new(InMemoryPermissionRequestsAdapter::new()),
            shells: Arc::new(PtyShellsAdapter::new(PtyShellsAdapterDeps {
                events: events.clone(),
            })),
            repositories,
            events,
            ids,
            clock,
            wait_for: Arc::new(SystemClockAdapter::new()),
        })
    }
}
