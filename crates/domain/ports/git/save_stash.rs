use crate::exceptions::GitResult;
use crate::value_objects::StashScope;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct SaveStashInput<'a> {
    pub dir: &'a str,
    /// `None` lets git describe it.
    pub message: Option<&'a str>,
    pub scope: StashScope,
}

/// Sets changes aside.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait SaveStash: Send + Sync {
    async fn execute<'a>(&self, input: SaveStashInput<'a>) -> GitResult<()>;
}
