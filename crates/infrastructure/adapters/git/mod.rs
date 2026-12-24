//! Git and the code host.

pub mod gh_pull_requests_adapter;
mod gh_pull_requests_wire;
pub mod git_branches_adapter;
pub mod git_checkpoints_adapter;
pub mod git_commits_adapter;
pub mod git_files_adapter;
pub mod git_operations_adapter;
pub mod git_output_adapter;
pub mod git_remotes_adapter;
pub mod git_repositories_adapter;
pub mod git_stashes_adapter;
pub mod git_tags_adapter;
pub mod git_worktrees_adapter;

pub use gh_pull_requests_adapter::*;
pub use git_branches_adapter::*;
pub use git_checkpoints_adapter::*;
pub use git_commits_adapter::*;
pub use git_files_adapter::*;
pub use git_operations_adapter::*;
pub use git_output_adapter::*;
pub use git_remotes_adapter::*;
pub use git_repositories_adapter::*;
pub use git_stashes_adapter::*;
pub use git_tags_adapter::*;
pub use git_worktrees_adapter::*;
