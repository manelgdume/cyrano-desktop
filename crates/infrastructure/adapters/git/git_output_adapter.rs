use crate::clients::git::GitClient;
use async_trait::async_trait;
use cyrano_domain::entities::GitRecord;
use cyrano_domain::exceptions::GitResult;
use cyrano_domain::ports::ListGitOutput;
use std::sync::Arc;

/// What [`GitOutputAdapter`] needs.
pub struct GitOutputAdapterDeps {
    pub git: Arc<GitClient>,
}

/// The commands the app ran, for the user to look at.
pub struct GitOutputAdapter {
    deps: GitOutputAdapterDeps,
}

impl GitOutputAdapter {
    pub fn new(deps: GitOutputAdapterDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl ListGitOutput for GitOutputAdapter {
    async fn execute(&self) -> GitResult<Vec<GitRecord>> {
        Ok(self.deps.git.records())
    }
}

#[cfg(test)]
#[path = "git_output_adapter_tests.rs"]
mod tests;
