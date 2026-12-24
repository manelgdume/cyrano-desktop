//! Plugins: MCP servers, hooks and skills.

use super::base::Core;
use cyrano_application::services::{
    CheckSkillNameService, CheckSkillNameServiceDeps, ConnectPluginServerService,
    ConnectPluginServerServiceDeps, GetPluginService, GetPluginServiceDeps, ListActivePluginsService,
    ListActivePluginsServiceDeps, ListPluginSkillsService, ListPluginSkillsServiceDeps,
    ListPluginStatusesService, ListPluginStatusesServiceDeps, RestartPluginServerService,
    RestartPluginServerServiceDeps, RunHookCommandService, RunHookCommandServiceDeps, RunMomentHooksService,
    RunMomentHooksServiceDeps, RunPluginHooksService, RunPluginHooksServiceDeps, StopPluginServerService,
    StopPluginServerServiceDeps,
};
use cyrano_application::use_cases::plugins;
use cyrano_infrastructure::adapters::plugins::{
    CuratedPluginsAdapter, FsSkillFilesAdapter, FsSkillFilesAdapterDeps, GitSkillPackagesAdapter,
    GitSkillPackagesAdapterDeps, McpRegistryAdapter, McpRegistryAdapterDeps, SuggestedSkillsAdapter,
};
use cyrano_infrastructure::clients::git::GitClient;
use cyrano_infrastructure::clients::mcp_registry::McpRegistryClient;
use std::sync::Arc;
use tauri::{AppHandle, Manager, Runtime};

pub(super) struct PluginsWiring {
    pub statuses: Arc<ListPluginStatusesService>,
    pub active: Arc<ListActivePluginsService>,
    pub connect: Arc<ConnectPluginServerService>,
    pub stop: Arc<StopPluginServerService>,
    pub restart: Arc<RestartPluginServerService>,
    pub run_hooks: Arc<RunPluginHooksService>,
    pub run_moment_hooks: Arc<RunMomentHooksService>,
    pub get_plugin: Arc<GetPluginService>,
    pub skills: Arc<ListPluginSkillsService>,
    pub skill_files: Arc<FsSkillFilesAdapter>,
    check_skill_name: Arc<CheckSkillNameService>,
}

impl PluginsWiring {
    pub(super) fn new(core: &Core) -> Self {
        let statuses = Arc::new(ListPluginStatusesService::new(ListPluginStatusesServiceDeps {
            plugins: core.repositories.plugins.clone(),
            servers: core.repositories.plugin_servers.clone(),
        }));
        let connect = Arc::new(ConnectPluginServerService::new(ConnectPluginServerServiceDeps {
            connect: core.mcp.clone(),
            events: core.events.clone(),
            servers: core.repositories.plugin_servers.clone(),
            secrets: core.repositories.secrets.clone(),
        }));
        let stop = Arc::new(StopPluginServerService::new(StopPluginServerServiceDeps {
            disconnect: core.mcp.clone(),
            events: core.events.clone(),
            servers: core.repositories.plugin_servers.clone(),
            routes: core.repositories.routes.clone(),
        }));
        let active = Arc::new(ListActivePluginsService::new(ListActivePluginsServiceDeps {
            plugins: core.repositories.plugins.clone(),
        }));
        let run_hooks = Self::hooks(core, &active);
        Self {
            restart: Arc::new(RestartPluginServerService::new(RestartPluginServerServiceDeps {
                stop: stop.clone(),
                connect: connect.clone(),
            })),
            run_moment_hooks: Arc::new(RunMomentHooksService::new(RunMomentHooksServiceDeps {
                get_session: core.get_session.clone(),
                get_project: core.get_project.clone(),
                run_hooks: run_hooks.clone(),
                wait_stopped: core.runs.clone(),
            })),
            get_plugin: Arc::new(GetPluginService::new(GetPluginServiceDeps {
                plugins: core.repositories.plugins.clone(),
            })),
            skills: Arc::new(ListPluginSkillsService::new(ListPluginSkillsServiceDeps {
                active: active.clone(),
            })),
            skill_files: Arc::new(FsSkillFilesAdapter::new(FsSkillFilesAdapterDeps {
                folder: core.data_dir.join("skills"),
            })),
            check_skill_name: Arc::new(CheckSkillNameService::new(CheckSkillNameServiceDeps {
                plugins: core.repositories.plugins.clone(),
            })),
            statuses,
            active,
            run_hooks,
            connect,
            stop,
        }
    }

    fn hooks(core: &Core, active: &Arc<ListActivePluginsService>) -> Arc<RunPluginHooksService> {
        Arc::new(RunPluginHooksService::new(RunPluginHooksServiceDeps {
            active: active.clone(),
            run_hook: Arc::new(RunHookCommandService::new(RunHookCommandServiceDeps {
                process: core.process.clone(),
            })),
        }))
    }

    pub(super) fn register<R: Runtime>(&self, app: &AppHandle<R>, core: &Core) {
        app.manage(plugins::ListPluginsUseCase::new(
            plugins::ListPluginsUseCaseDeps {
                statuses: self.statuses.clone(),
            },
        ));
        app.manage(plugins::InstallPluginUseCase::new(
            plugins::InstallPluginUseCaseDeps {
                check_skill_name: self.check_skill_name.clone(),
                plugins: core.repositories.plugins.clone(),
                restart: self.restart.clone(),
                secrets: core.repositories.secrets.clone(),
                events: core.events.clone(),
                ids: core.ids.clone(),
                clock: core.clock.clone(),
            },
        ));
        app.manage(plugins::TogglePluginUseCase::new(
            plugins::TogglePluginUseCaseDeps {
                get_plugin: self.get_plugin.clone(),
                plugins: core.repositories.plugins.clone(),
                stop: self.stop.clone(),
                events: core.events.clone(),
            },
        ));
        app.manage(plugins::RestartPluginUseCase::new(
            plugins::RestartPluginUseCaseDeps {
                get_plugin: self.get_plugin.clone(),
                restart: self.restart.clone(),
            },
        ));
        app.manage(plugins::UninstallPluginUseCase::new(
            plugins::UninstallPluginUseCaseDeps {
                get_plugin: self.get_plugin.clone(),
                plugins: core.repositories.plugins.clone(),
                stop: self.stop.clone(),
                secrets: core.repositories.secrets.clone(),
                delete_files: self.skill_files.clone(),
                events: core.events.clone(),
            },
        ));
        Self::register_catalog(app);
        self.register_skills(app, core);
    }

    /// What there is to install.
    fn register_catalog<R: Runtime>(app: &AppHandle<R>) {
        app.manage(plugins::ListCatalogUseCase::new(
            plugins::ListCatalogUseCaseDeps {
                curated: Arc::new(CuratedPluginsAdapter::new()),
                suggested_skills: Arc::new(SuggestedSkillsAdapter::new()),
            },
        ));
        app.manage(plugins::SearchRegistryUseCase::new(
            plugins::SearchRegistryUseCaseDeps {
                registry: Arc::new(McpRegistryAdapter::new(McpRegistryAdapterDeps {
                    registry: Arc::new(McpRegistryClient::new(McpRegistryClient::URL)),
                })),
            },
        ));
    }

    /// What is only for skills.
    fn register_skills<R: Runtime>(&self, app: &AppHandle<R>, core: &Core) {
        // Its own client: what the app downloads is not part of the git output of a project.
        let packages = Arc::new(GitSkillPackagesAdapter::new(GitSkillPackagesAdapterDeps {
            git: Arc::new(GitClient::new()),
        }));
        app.manage(plugins::FindSkillsUseCase::new(plugins::FindSkillsUseCaseDeps {
            packages: packages.clone(),
        }));
        app.manage(plugins::InstallSkillsUseCase::new(
            plugins::InstallSkillsUseCaseDeps {
                packages,
                check_name: self.check_skill_name.clone(),
                save_files: self.skill_files.clone(),
                delete_files: self.skill_files.clone(),
                plugins: core.repositories.plugins.clone(),
                events: core.events.clone(),
                ids: core.ids.clone(),
                clock: core.clock.clone(),
            },
        ));
        app.manage(plugins::UpdateSkillUseCase::new(
            plugins::UpdateSkillUseCaseDeps {
                get_plugin: self.get_plugin.clone(),
                check_name: self.check_skill_name.clone(),
                plugins: core.repositories.plugins.clone(),
                events: core.events.clone(),
            },
        ));
    }
}
