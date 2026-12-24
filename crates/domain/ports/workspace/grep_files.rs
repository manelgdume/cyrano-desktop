use crate::entities::GrepMatch;
use crate::exceptions::WorkspaceResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct GrepFilesInput<'a> {
    pub root: &'a str,
    pub pattern: &'a str,
    /// Optional glob filter.
    pub include: Option<&'a str>,
    pub limit: usize,
}

/// Lines matching a regex, honoring `.gitignore`.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait GrepFiles: Send + Sync {
    async fn execute<'a>(&self, input: GrepFilesInput<'a>) -> WorkspaceResult<Vec<GrepMatch>>;
}
