use crate::entities::ProcessOutput;
use crate::exceptions::ProcessResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct RunProcessInput<'a> {
    pub command: &'a str,
    pub cwd: &'a str,
    pub timeout_ms: u64,
    /// Extra environment variables (hooks get the tool call this way, never spliced into the
    /// command line).
    pub env: &'a [(String, String)],
}

/// Runs a shell command to completion.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait RunProcess: Send + Sync {
    async fn execute<'a>(&self, input: RunProcessInput<'a>) -> ProcessResult<ProcessOutput>;
}
