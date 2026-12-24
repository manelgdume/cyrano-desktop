//! The GitHub CLI (`gh`).

use crate::clients::process::{CommandLine, CommandOutput};
use cyrano_domain::exceptions::GitResult;

/// Runs `gh`, with the user's own `gh auth login`.
pub struct GhClient {
    gh: CommandLine,
}

impl Default for GhClient {
    fn default() -> Self {
        Self {
            gh: CommandLine::new("gh"),
        }
    }
}

impl GhClient {
    pub fn new() -> Self {
        Self::default()
    }

    /// Fails only when `gh` can not run: it may not be installed.
    pub(crate) async fn run(&self, dir: &str, args: &[&str]) -> GitResult<CommandOutput> {
        self.gh.run(dir, args, &[]).await
    }
}
