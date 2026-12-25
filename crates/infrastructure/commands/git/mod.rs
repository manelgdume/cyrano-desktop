//! Tauri commands of this feature: one per file.

mod change_branch_command;
mod change_files_command;
mod change_remote_command;
mod change_stash_command;
mod change_tag_command;
mod change_worktree_command;
mod clone_repository_command;
mod commit_changes_command;
mod create_pull_request_command;
mod get_branch_file_command;
mod get_changes_command;
mod get_file_view_command;
mod get_graph_command;
mod get_pull_request_command;
mod get_stash_command;
mod get_workdir_command;
mod list_branch_files_command;
mod list_branches_command;
mod list_files_command;
mod list_git_output_command;
mod list_remotes_command;
mod list_stashes_command;
mod list_tags_command;
mod list_worktrees_command;
mod resolve_operation_command;
mod save_file_command;
mod switch_branch_command;
mod sync_branch_command;
mod undo_commit_command;

pub use change_branch_command::*;
pub use change_files_command::*;
pub use change_remote_command::*;
pub use change_stash_command::*;
pub use change_tag_command::*;
pub use change_worktree_command::*;
pub use clone_repository_command::*;
pub use commit_changes_command::*;
pub use create_pull_request_command::*;
pub use get_branch_file_command::*;
pub use get_changes_command::*;
pub use get_file_view_command::*;
pub use get_graph_command::*;
pub use get_pull_request_command::*;
pub use get_stash_command::*;
pub use get_workdir_command::*;
pub use list_branch_files_command::*;
pub use list_branches_command::*;
pub use list_files_command::*;
pub use list_git_output_command::*;
pub use list_remotes_command::*;
pub use list_stashes_command::*;
pub use list_tags_command::*;
pub use list_worktrees_command::*;
pub use resolve_operation_command::*;
pub use save_file_command::*;
pub use switch_branch_command::*;
pub use sync_branch_command::*;
pub use undo_commit_command::*;

use crate::ipc::IpcError;
use crate::request::{parse_id, parse_opt_id};
use cyrano_application::request::GitTarget;

fn target(project_id: &str, session_id: Option<&str>) -> Result<GitTarget, IpcError> {
    Ok(GitTarget {
        project_id: parse_id(project_id, "project")?,
        session_id: parse_opt_id(session_id, "session")?,
    })
}
