//! Git and the code host.

use cyrano_infrastructure::adapters::git::{
    GhPullRequestsAdapter, GhPullRequestsAdapterDeps, GitBranchesAdapter, GitBranchesAdapterDeps,
    GitCheckpointsAdapter, GitCheckpointsAdapterDeps, GitCommitsAdapter, GitCommitsAdapterDeps,
    GitFilesAdapter, GitFilesAdapterDeps, GitOperationsAdapter, GitOperationsAdapterDeps, GitOutputAdapter,
    GitOutputAdapterDeps, GitRemotesAdapter, GitRemotesAdapterDeps, GitRepositoriesAdapter,
    GitRepositoriesAdapterDeps, GitStashesAdapter, GitStashesAdapterDeps, GitTagsAdapter, GitTagsAdapterDeps,
    GitWorktreesAdapter, GitWorktreesAdapterDeps,
};
use cyrano_infrastructure::clients::git::GitClient;
use cyrano_infrastructure::clients::github::GhClient;
use std::sync::Arc;

/// Every adapter runs git through the same client, which keeps what it ran.
pub(super) struct GitAdapters {
    pub repositories: Arc<GitRepositoriesAdapter>,
    pub files: Arc<GitFilesAdapter>,
    pub commits: Arc<GitCommitsAdapter>,
    pub branches: Arc<GitBranchesAdapter>,
    pub operations: Arc<GitOperationsAdapter>,
    pub remotes: Arc<GitRemotesAdapter>,
    pub tags: Arc<GitTagsAdapter>,
    pub stashes: Arc<GitStashesAdapter>,
    pub worktrees: Arc<GitWorktreesAdapter>,
    pub checkpoints: Arc<GitCheckpointsAdapter>,
    pub output: Arc<GitOutputAdapter>,
    pub pull_requests: Arc<GhPullRequestsAdapter>,
}

impl GitAdapters {
    pub(super) fn new() -> Self {
        let git = Arc::new(GitClient::new());
        macro_rules! adapter {
            ($adapter:ident, $deps:ident) => {
                Arc::new($adapter::new($deps { git: git.clone() }))
            };
        }
        Self {
            repositories: adapter!(GitRepositoriesAdapter, GitRepositoriesAdapterDeps),
            files: adapter!(GitFilesAdapter, GitFilesAdapterDeps),
            commits: adapter!(GitCommitsAdapter, GitCommitsAdapterDeps),
            branches: adapter!(GitBranchesAdapter, GitBranchesAdapterDeps),
            operations: adapter!(GitOperationsAdapter, GitOperationsAdapterDeps),
            remotes: adapter!(GitRemotesAdapter, GitRemotesAdapterDeps),
            tags: adapter!(GitTagsAdapter, GitTagsAdapterDeps),
            stashes: adapter!(GitStashesAdapter, GitStashesAdapterDeps),
            worktrees: adapter!(GitWorktreesAdapter, GitWorktreesAdapterDeps),
            checkpoints: adapter!(GitCheckpointsAdapter, GitCheckpointsAdapterDeps),
            output: adapter!(GitOutputAdapter, GitOutputAdapterDeps),
            pull_requests: Arc::new(GhPullRequestsAdapter::new(GhPullRequestsAdapterDeps {
                gh: Arc::new(GhClient::new()),
            })),
        }
    }
}
