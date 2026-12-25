use crate::entities::SessionId;
use crate::exceptions::ProcessResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct StartCommandInput<'a> {
    /// Whose it is: it ends with the session's run.
    pub session_id: SessionId,
    pub command: &'a str,
    pub cwd: &'a str,
}

/// Starts a shell command that goes on in the background. Gives its number in the session, from 1.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait StartCommand: Send + Sync {
    async fn execute<'a>(&self, input: StartCommandInput<'a>) -> ProcessResult<u32>;
}
