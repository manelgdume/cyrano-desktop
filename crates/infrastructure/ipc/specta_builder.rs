use crate::commands::{
    agents, git, permissions, plugins, projects, providers, sessions, settings, system, terminals, usage,
};
use tauri_specta::{collect_commands, collect_events, Builder};

/// Every command and event exposed to the UI. Used for the invoke handler and for TS generation.
/// Generic over the runtime so end-to-end tests can mount it on Tauri's mock runtime.
#[expect(clippy::too_many_lines, reason = "the list of every command and event")]
pub fn specta_builder<R: tauri::Runtime>() -> Builder<R> {
    Builder::<R>::new()
        .commands(collect_commands![
            system::get_app_info_command,
            projects::list_projects_command,
            projects::create_project_command,
            projects::delete_project_command,
            sessions::list_sessions_command,
            sessions::start_agent_session_command,
            sessions::archive_session_command,
            sessions::delete_session_command,
            sessions::send_message_command,
            sessions::stop_session_command,
            sessions::stop_all_sessions_command,
            sessions::resolve_permission_command,
            sessions::get_session_history_command,
            sessions::get_attachment_command,
            sessions::update_session_command,
            sessions::list_inbox_command,
            sessions::search_sessions_command,
            sessions::list_rewind_files_command,
            sessions::rewind_session_command,
            sessions::fork_session_command,
            settings::get_settings_command,
            settings::update_settings_command,
            providers::list_providers_command,
            providers::save_provider_key_command,
            providers::delete_provider_key_command,
            providers::test_provider_command,
            providers::list_models_command,
            providers::scan_local_servers_command,
            providers::create_custom_endpoint_command,
            providers::delete_custom_endpoint_command,
            agents::describe_agent_mode_command,
            permissions::list_permission_modes_command,
            permissions::list_permission_rules_command,
            permissions::delete_permission_rule_command,
            usage::get_usage_command,
            git::get_changes_command,
            git::get_file_view_command,
            git::save_file_command,
            git::list_files_command,
            git::list_branch_files_command,
            git::get_branch_file_command,
            git::change_files_command,
            git::commit_changes_command,
            git::undo_commit_command,
            git::sync_branch_command,
            git::list_stashes_command,
            git::change_stash_command,
            git::switch_branch_command,
            git::change_branch_command,
            git::resolve_operation_command,
            git::list_remotes_command,
            git::change_remote_command,
            git::list_tags_command,
            git::change_tag_command,
            git::list_worktrees_command,
            git::change_worktree_command,
            git::clone_repository_command,
            git::get_stash_command,
            git::list_git_output_command,
            git::get_graph_command,
            git::list_branches_command,
            git::create_pull_request_command,
            git::get_pull_request_command,
            git::get_workdir_command,
            terminals::list_terminals_command,
            terminals::open_terminal_command,
            terminals::write_terminal_command,
            terminals::resize_terminal_command,
            terminals::reopen_terminal_command,
            terminals::close_terminal_command,
            plugins::list_plugins_command,
            plugins::list_catalog_command,
            plugins::search_registry_command,
            plugins::install_plugin_command,
            plugins::toggle_plugin_command,
            plugins::restart_plugin_command,
            plugins::uninstall_plugin_command,
            plugins::find_skills_command,
            plugins::install_skills_command,
            plugins::update_skill_command,
        ])
        .events(collect_events![
            crate::response::SessionUpdatedEventResponse,
            crate::response::AgentRunUpdatedEventResponse,
            crate::response::AgentActivityChangedEventResponse,
            crate::response::AssistantDeltaEventResponse,
            crate::response::MessageAddedEventResponse,
            crate::response::ToolCallUpdatedEventResponse,
            crate::response::PermissionRequestedEventResponse,
            crate::response::PermissionResolvedEventResponse,
            crate::response::ChangesUpdatedEventResponse,
            crate::response::TerminalOutputEventResponse,
            crate::response::TerminalExitedEventResponse,
            crate::response::PluginsUpdatedEventResponse,
        ])
        // Only `serde_json::Value` (tool inputs, meta) and the token totals carry 64 bits, far from
        // what a JS number loses; every other response field is u32/i32.
        .dangerously_cast_bigints_to_number()
}

/// Writes the TypeScript bindings for the UI.
pub fn export_bindings(path: &std::path::Path) -> Result<(), String> {
    let typescript = specta_typescript::Typescript::default()
        .header("// Generated by tauri-specta from crates/infrastructure (commands, events, request, response). Do not edit.\n");
    specta_builder::<tauri::Wry>()
        .export(typescript, path)
        .map_err(|e| e.to_string())
}

/// Regenerates `ui/src/ipc/bindings.ts`
/// (`cargo test -p cyrano-infrastructure export_typescript_bindings`). CI runs it and fails if
/// the file changed (`git diff --exit-code ui/src/ipc/bindings.ts`).
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_typescript_bindings() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/src/ipc/bindings.ts");
        export_bindings(&path).expect("export bindings");
        let ts = std::fs::read_to_string(&path).unwrap();
        for name in [
            "createProjectCommand",
            "startAgentSessionCommand",
            "updateSettingsCommand",
            "UpdateSessionCommandRequest",
            "ListSessionsCommandResponse",
            "sessionUpdatedEventResponse",
            "SessionStatusResponse",
        ] {
            assert!(ts.contains(name), "bindings must contain {name}");
        }
    }
}
