//! The agent loop: prompt, model, tools and permissions.

use super::base::Core;
use super::late_run_subagent::LateRunSubagent;
use super::plugins::PluginsWiring;
use super::providers::ProvidersWiring;
use super::usage::UsageWiring;
use cyrano_application::factories::{ToolFactory, ToolFactoryDeps};
use cyrano_application::services::{
    AskAgentModelService, AskAgentModelServiceDeps, AuthorizeToolCallService, AuthorizeToolCallServiceDeps,
    BuildAgentRequestService, BuildAgentRequestServiceDeps, CallPluginToolService, CallPluginToolServiceDeps,
    CompactConversationService, CompactConversationServiceDeps, EndAgentRunService, EndAgentRunServiceDeps,
    ExecuteToolService, ExecuteToolServiceDeps, ListPluginToolSpecsService, ListPluginToolSpecsServiceDeps,
    ListToolSpecsService, ListToolSpecsServiceDeps, LoadPromptAttachmentsService,
    LoadPromptAttachmentsServiceDeps, PrepareWorktreeService, PrepareWorktreeServiceDeps,
    ReadProjectInstructionsService, ReadProjectInstructionsServiceDeps, ResolveModelService,
    ResolveModelServiceDeps, RunAgentService, RunAgentServiceDeps, RunPluginAfterHooksService,
    RunPluginAfterHooksServiceDeps, RunPluginBeforeHooksService, RunPluginBeforeHooksServiceDeps,
    RunSubagentService, RunSubagentServiceDeps, RunToolCallsService, RunToolCallsServiceDeps,
    SaveAgentRunService, SaveAgentRunServiceDeps, StartAgentService, StartAgentServiceDeps,
    StreamAgentTurnService, StreamAgentTurnServiceDeps,
};
use cyrano_application::use_cases::{agents, permissions};
use cyrano_domain::ports::StopAllCommands;
use std::sync::Arc;
use tauri::{AppHandle, Manager, Runtime};

pub(super) struct AgentWiring {
    pub worktrees: Arc<PrepareWorktreeService>,
    pub tool_specs: Arc<ListToolSpecsService>,
    pub start_agent: Arc<StartAgentService>,
    end_run: Arc<EndAgentRunService>,
}

impl AgentWiring {
    pub(super) fn new(core: &Core, providers: &ProvidersWiring, plugins: &PluginsWiring) -> Self {
        let save_run = Arc::new(SaveAgentRunService::new(SaveAgentRunServiceDeps {
            runs: core.repositories.runs.clone(),
            events: core.events.clone(),
        }));
        let worktrees = Self::worktrees(core);
        let tool_specs = Self::tool_specs(core, plugins);
        let run_subagent = Arc::new(LateRunSubagent::default());
        let runner = Arc::new(RunAgentService::new(RunAgentServiceDeps {
            get_session: core.get_session.clone(),
            update_session: core.update_session.clone(),
            get_project: core.get_project.clone(),
            messages: core.repositories.messages.clone(),
            tool_calls: core.repositories.tool_calls.clone(),
            resolve_model: Self::resolve_model(core, providers),
            ask_model: Self::ask_model(core, providers, plugins, tool_specs.clone()),
            run_tools: Self::run_tools(core, plugins, &save_run, &run_subagent),
            save_run: save_run.clone(),
            worktrees: worktrees.clone(),
            checkpoints: core.git.checkpoints.clone(),
            run_hooks: plugins.run_moment_hooks.clone(),
            events: core.events.clone(),
            ids: core.ids.clone(),
            clock: core.clock.clone(),
        }));
        let end_run = Self::end_run(core, &save_run);
        run_subagent.set(Self::run_subagent(core, &runner, &end_run));
        Self {
            start_agent: Self::start_agent(core, plugins, runner, save_run, end_run.clone()),
            end_run,
            worktrees,
            tool_specs,
        }
    }

    fn worktrees(core: &Core) -> Arc<PrepareWorktreeService> {
        let base_dir = core.data_dir.join("worktrees");
        Arc::new(PrepareWorktreeService::new(PrepareWorktreeServiceDeps {
            is_repository: core.git.repositories.clone(),
            has_commits: core.git.repositories.clone(),
            create_worktree: core.git.worktrees.clone(),
            file_exists: core.files.clone(),
            settings: core.repositories.settings.clone(),
            update_session: core.update_session.clone(),
            base_dir: base_dir.to_string_lossy().replace('\\', "/"),
        }))
    }

    fn tool_specs(core: &Core, plugins: &PluginsWiring) -> Arc<ListToolSpecsService> {
        Arc::new(ListToolSpecsService::new(ListToolSpecsServiceDeps {
            external: Arc::new(ListPluginToolSpecsService::new(ListPluginToolSpecsServiceDeps {
                active: plugins.active.clone(),
                connect: plugins.connect.clone(),
                routes: core.repositories.routes.clone(),
            })),
            skills: plugins.skills.clone(),
        }))
    }

    fn resolve_model(core: &Core, providers: &ProvidersWiring) -> Arc<ResolveModelService> {
        Arc::new(ResolveModelService::new(ResolveModelServiceDeps {
            settings: core.repositories.settings.clone(),
            visible: providers.visible_models.clone(),
        }))
    }

    fn ask_model(
        core: &Core,
        providers: &ProvidersWiring,
        plugins: &PluginsWiring,
        tool_specs: Arc<ListToolSpecsService>,
    ) -> Arc<AskAgentModelService> {
        let stream_turn = Self::stream_turn(core, providers);
        Arc::new(AskAgentModelService::new(AskAgentModelServiceDeps {
            models: providers.all_models.clone(),
            build_request: Self::build_request(core, providers, plugins, tool_specs),
            stream_turn: stream_turn.clone(),
            compact: Arc::new(CompactConversationService::new(CompactConversationServiceDeps {
                messages: core.repositories.messages.clone(),
                stream_turn,
                events: core.events.clone(),
                ids: core.ids.clone(),
                clock: core.clock.clone(),
            })),
        }))
    }

    fn build_request(
        core: &Core,
        providers: &ProvidersWiring,
        plugins: &PluginsWiring,
        tool_specs: Arc<ListToolSpecsService>,
    ) -> Arc<BuildAgentRequestService> {
        Arc::new(BuildAgentRequestService::new(BuildAgentRequestServiceDeps {
            settings: core.repositories.settings.clone(),
            messages: core.repositories.messages.clone(),
            tool_specs,
            load_attachments: Arc::new(LoadPromptAttachmentsService::new(
                LoadPromptAttachmentsServiceDeps {
                    attachments: core.repositories.attachments.clone(),
                    extract_text: core.office_text.clone(),
                    models: providers.all_models.clone(),
                },
            )),
            instructions: Arc::new(ReadProjectInstructionsService::new(
                ReadProjectInstructionsServiceDeps {
                    read_file: core.files.clone(),
                },
            )),
            skills: plugins.skills.clone(),
        }))
    }

    fn stream_turn(core: &Core, providers: &ProvidersWiring) -> Arc<StreamAgentTurnService> {
        Arc::new(StreamAgentTurnService::new(StreamAgentTurnServiceDeps {
            provider_config: providers.provider_config.clone(),
            stream: core.llm.clone(),
            record_usage: UsageWiring::record_usage(core),
            wait_stopped: core.runs.clone(),
            wait_for: core.wait_for.clone(),
            events: core.events.clone(),
        }))
    }

    fn start_agent(
        core: &Core,
        plugins: &PluginsWiring,
        runner: Arc<RunAgentService>,
        save_run: Arc<SaveAgentRunService>,
        end_run: Arc<EndAgentRunService>,
    ) -> Arc<StartAgentService> {
        Arc::new(StartAgentService::new(StartAgentServiceDeps {
            runner,
            save_run,
            end_run,
            run_hooks: plugins.run_moment_hooks.clone(),
            runs: core.repositories.runs.clone(),
            settings: core.repositories.settings.clone(),
            claim_slot: core.runs.clone(),
            wait_slot: core.runs.clone(),
            release_slot: core.runs.clone(),
            events: core.events.clone(),
            ids: core.ids.clone(),
            clock: core.clock.clone(),
        }))
    }

    fn run_subagent(
        core: &Core,
        runner: &Arc<RunAgentService>,
        end_run: &Arc<EndAgentRunService>,
    ) -> Arc<RunSubagentService> {
        Arc::new(RunSubagentService::new(RunSubagentServiceDeps {
            runner: runner.clone(),
            end_run: end_run.clone(),
            sessions: core.repositories.sessions.clone(),
            runs: core.repositories.runs.clone(),
            messages: core.repositories.messages.clone(),
            tool_calls: core.repositories.tool_calls.clone(),
            register: core.runs.clone(),
            release_slot: core.runs.clone(),
            events: core.events.clone(),
            ids: core.ids.clone(),
            clock: core.clock.clone(),
        }))
    }

    fn end_run(core: &Core, save_run: &Arc<SaveAgentRunService>) -> Arc<EndAgentRunService> {
        Arc::new(EndAgentRunService::new(EndAgentRunServiceDeps {
            runs: core.repositories.runs.clone(),
            save_run: save_run.clone(),
            tool_calls: core.repositories.tool_calls.clone(),
            get_session: core.get_session.clone(),
            get_project: core.get_project.clone(),
            checkpoints: core.git.checkpoints.clone(),
            drop_permissions: core.permissions.clone(),
            stop_commands: core.background.clone(),
            release_slot: core.runs.clone(),
            events: core.events.clone(),
            clock: core.clock.clone(),
        }))
    }

    /// Tools run once the permission check lets them.
    fn run_tools(
        core: &Core,
        plugins: &PluginsWiring,
        save_run: &Arc<SaveAgentRunService>,
        run_subagent: &Arc<LateRunSubagent>,
    ) -> Arc<RunToolCallsService> {
        Arc::new(RunToolCallsService::new(RunToolCallsServiceDeps {
            rules: core.repositories.rules.clone(),
            tool_calls: core.repositories.tool_calls.clone(),
            messages: core.repositories.messages.clone(),
            authorize: Self::authorize(core, plugins, save_run),
            executor: Self::executor(core, plugins, run_subagent),
            store_attachments: core.store_attachments.clone(),
            wait_stopped: core.runs.clone(),
            events: core.events.clone(),
            ids: core.ids.clone(),
            clock: core.clock.clone(),
        }))
    }

    /// Runs a tool through the built-in factory or a plugin, with the plugins' hooks around it.
    fn executor(
        core: &Core,
        plugins: &PluginsWiring,
        run_subagent: &Arc<LateRunSubagent>,
    ) -> Arc<ExecuteToolService> {
        Arc::new(ExecuteToolService::new(ExecuteToolServiceDeps {
            tools: Arc::new(ToolFactory::new(ToolFactoryDeps {
                read_file: core.files.clone(),
                read_binary_file: core.files.clone(),
                write_file: core.files.clone(),
                file_exists: core.files.clone(),
                list_directory: core.files.clone(),
                glob: core.files.clone(),
                grep: core.files.clone(),
                run_process: core.process.clone(),
                start_command: core.background.clone(),
                read_command_output: core.background.clone(),
                stop_command: core.background.clone(),
                run_subagent: run_subagent.clone(),
                skills: plugins.skills.clone(),
                read_skill_file: plugins.skill_files.clone(),
                locate_skill_files: plugins.skill_files.clone(),
            })),
            external: Arc::new(CallPluginToolService::new(CallPluginToolServiceDeps {
                call_mcp: core.mcp.clone(),
                routes: core.repositories.routes.clone(),
            })),
            before: Arc::new(RunPluginBeforeHooksService::new(
                RunPluginBeforeHooksServiceDeps {
                    run_hooks: plugins.run_hooks.clone(),
                },
            )),
            after: Arc::new(RunPluginAfterHooksService::new(RunPluginAfterHooksServiceDeps {
                run_hooks: plugins.run_hooks.clone(),
            })),
        }))
    }

    fn authorize(
        core: &Core,
        plugins: &PluginsWiring,
        save_run: &Arc<SaveAgentRunService>,
    ) -> Arc<AuthorizeToolCallService> {
        Arc::new(AuthorizeToolCallService::new(AuthorizeToolCallServiceDeps {
            get_session: core.get_session.clone(),
            runs: core.repositories.runs.clone(),
            settings: core.repositories.settings.clone(),
            rules: core.repositories.rules.clone(),
            tool_calls: core.repositories.tool_calls.clone(),
            register_permission: core.permissions.clone(),
            wait_permission: core.permissions.clone(),
            wait_stopped: core.runs.clone(),
            save_run: save_run.clone(),
            run_hooks: plugins.run_moment_hooks.clone(),
            events: core.events.clone(),
            ids: core.ids.clone(),
            clock: core.clock.clone(),
        }))
    }

    /// Runs from a previous launch cannot continue: they are ended before anything else.
    pub(super) async fn recover(&self, core: &Core) -> Result<(), Box<dyn std::error::Error>> {
        agents::RecoverAgentRunsUseCase::new(agents::RecoverAgentRunsUseCaseDeps {
            runs: core.repositories.runs.clone(),
            end_run: self.end_run.clone(),
        })
        .execute()
        .await?;
        Ok(())
    }

    pub(super) fn register<R: Runtime>(&self, app: &AppHandle<R>, core: &Core) {
        let commands: Arc<dyn StopAllCommands> = core.background.clone();
        app.manage(commands);
        app.manage(agents::DescribeAgentModeUseCase::new(
            agents::DescribeAgentModeUseCaseDeps {
                tool_specs: self.tool_specs.clone(),
            },
        ));
        app.manage(permissions::ListPermissionModesUseCase::new());
        app.manage(permissions::ListPermissionRulesUseCase::new(
            permissions::ListPermissionRulesUseCaseDeps {
                rules: core.repositories.rules.clone(),
            },
        ));
        app.manage(permissions::DeletePermissionRuleUseCase::new(
            permissions::DeletePermissionRuleUseCaseDeps {
                rules: core.repositories.rules.clone(),
            },
        ));
    }
}
