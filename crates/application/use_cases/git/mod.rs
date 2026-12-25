//! The right panel: Changes, Files, the file viewer, Graph and pull requests.
//!
//! Every use case acts on a [`GitTarget`](crate::request::GitTarget): a session's worktree,
//! or the project folder.

mod change_branch_use_case;
mod change_files_use_case;
mod change_remote_use_case;
mod change_stash_use_case;
mod change_tag_use_case;
mod change_worktree_use_case;
mod clone_repository_use_case;
mod commit_changes_use_case;
mod create_pull_request_use_case;
mod get_branch_file_use_case;
mod get_changes_use_case;
mod get_file_view_use_case;
mod get_graph_use_case;
mod get_pull_request_use_case;
mod get_stash_use_case;
mod get_workdir_use_case;
mod list_branch_files_use_case;
mod list_branches_use_case;
mod list_files_use_case;
mod list_git_output_use_case;
mod list_remotes_use_case;
mod list_stashes_use_case;
mod list_tags_use_case;
mod list_worktrees_use_case;
mod resolve_operation_use_case;
mod save_file_use_case;
mod switch_branch_use_case;
mod sync_branch_use_case;
mod undo_commit_use_case;

pub use change_branch_use_case::*;
pub use change_files_use_case::*;
pub use change_remote_use_case::*;
pub use change_stash_use_case::*;
pub use change_tag_use_case::*;
pub use change_worktree_use_case::*;
pub use clone_repository_use_case::*;
pub use commit_changes_use_case::*;
pub use create_pull_request_use_case::*;
pub use get_branch_file_use_case::*;
pub use get_changes_use_case::*;
pub use get_file_view_use_case::*;
pub use get_graph_use_case::*;
pub use get_pull_request_use_case::*;
pub use get_stash_use_case::*;
pub use get_workdir_use_case::*;
pub use list_branch_files_use_case::*;
pub use list_branches_use_case::*;
pub use list_files_use_case::*;
pub use list_git_output_use_case::*;
pub use list_remotes_use_case::*;
pub use list_stashes_use_case::*;
pub use list_tags_use_case::*;
pub use list_worktrees_use_case::*;
pub use resolve_operation_use_case::*;
pub use save_file_use_case::*;
pub use switch_branch_use_case::*;
pub use sync_branch_use_case::*;
pub use undo_commit_use_case::*;
