//! Composition root: the only place that knows concrete adapters.
//! Builds the repositories ([`repositories`]) and the adapters ([`base`]) → each feature's services → use cases, and
//! registers each use case as its own Tauri state, so every command receives only the use
//! case it runs. A new feature gets its own module here.
//!
//! `CYRANO_SECRETS=memory` keeps API keys in memory instead of the OS keychain (for end-to-end
//! tests).

mod agent;
mod base;
mod git;
mod late_run_subagent;
mod plugins;
mod providers;
mod repositories;
mod sessions;
mod usage;
mod workspace;

use self::agent::AgentWiring;
use self::base::Core;
use self::plugins::PluginsWiring;
use self::providers::ProvidersWiring;
use self::sessions::SessionsWiring;
use self::usage::UsageWiring;
use self::workspace::WorkspaceWiring;
use cyrano_application::use_cases::{settings, system};
use std::path::Path;
use tauri::{AppHandle, Manager, Runtime};

pub async fn register_use_cases<R: Runtime>(
    app: &AppHandle<R>,
    data_dir: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let core = Core::new(app, data_dir).await?;

    let providers = ProvidersWiring::new(&core);
    let plugins = PluginsWiring::new(&core);
    let agent = AgentWiring::new(&core, &providers, &plugins);
    agent.recover(&core).await?;

    app.manage(system::GetAppInfoUseCase::new(system::GetAppInfoUseCaseDeps {
        version: env!("CARGO_PKG_VERSION").into(),
    }));
    app.manage(settings::GetSettingsUseCase::new(
        settings::GetSettingsUseCaseDeps {
            settings: core.repositories.settings.clone(),
        },
    ));
    app.manage(settings::UpdateSettingsUseCase::new(
        settings::UpdateSettingsUseCaseDeps {
            settings: core.repositories.settings.clone(),
        },
    ));
    providers.register(app, &core);
    plugins.register(app, &core);
    agent.register(app, &core);
    SessionsWiring::register(app, &core, &agent);
    UsageWiring::register(app, &core, &providers);
    WorkspaceWiring::register(app, &core);
    Ok(())
}
