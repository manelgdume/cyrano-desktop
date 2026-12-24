use crate::clients::git::GitClient;
use async_trait::async_trait;
use cyrano_domain::entities::Tag;
use cyrano_domain::exceptions::GitResult;
use cyrano_domain::ports::{
    CreateTag, CreateTagInput, DeleteRemoteTag, DeleteRemoteTagInput, DeleteTag, DeleteTagInput,
    ListRemoteTags, ListRemoteTagsInput, ListTags, PushTags,
};
use std::sync::Arc;

/// What [`GitTagsAdapter`] needs.
pub struct GitTagsAdapterDeps {
    pub git: Arc<GitClient>,
}

/// Tags, here and in the remotes.
pub struct GitTagsAdapter {
    deps: GitTagsAdapterDeps,
}

impl GitTagsAdapter {
    pub fn new(deps: GitTagsAdapterDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl ListTags for GitTagsAdapter {
    async fn execute(&self, dir: &str) -> GitResult<Vec<Tag>> {
        let raw = self
            .deps
            .git
            .run(
                dir,
                &[
                    "for-each-ref",
                    "--sort=-creatordate",
                    "--format=%(refname:strip=2)%1f%(contents:subject)",
                    "refs/tags",
                ],
            )
            .await?;
        Ok(raw
            .lines()
            .filter_map(|line| line.split_once('\u{1f}'))
            .map(|(name, summary)| Tag {
                name: name.to_string(),
                summary: summary.to_string(),
            })
            .collect())
    }
}

#[async_trait]
impl ListRemoteTags for GitTagsAdapter {
    async fn execute<'a>(&self, input: ListRemoteTagsInput<'a>) -> GitResult<Vec<String>> {
        let raw = self
            .deps
            .git
            .run(input.dir, &["ls-remote", "--tags", "--refs", input.remote])
            .await?;
        Ok(raw
            .lines()
            .filter_map(|line| line.split_once("refs/tags/"))
            .map(|(_, name)| name.trim().to_string())
            .collect())
    }
}

#[async_trait]
impl CreateTag for GitTagsAdapter {
    async fn execute<'a>(&self, input: CreateTagInput<'a>) -> GitResult<()> {
        let CreateTagInput { dir, name, message } = input;
        match message {
            Some(message) => {
                self.deps
                    .git
                    .run_quiet(dir, &["tag", "-a", name, "-m", message])
                    .await
            }
            None => self.deps.git.run_quiet(dir, &["tag", name]).await,
        }
    }
}

#[async_trait]
impl DeleteTag for GitTagsAdapter {
    async fn execute<'a>(&self, input: DeleteTagInput<'a>) -> GitResult<()> {
        self.deps
            .git
            .run_quiet(input.dir, &["tag", "-d", input.name])
            .await
    }
}

#[async_trait]
impl DeleteRemoteTag for GitTagsAdapter {
    async fn execute<'a>(&self, input: DeleteRemoteTagInput<'a>) -> GitResult<()> {
        let reference = format!("refs/tags/{}", input.name);
        self.deps
            .git
            .run_quiet(input.dir, &["push", "-q", input.remote, "--delete", &reference])
            .await
    }
}

#[async_trait]
impl PushTags for GitTagsAdapter {
    async fn execute(&self, dir: &str) -> GitResult<()> {
        let remote = self.deps.git.required_remote(dir).await?;
        self.deps
            .git
            .run_quiet(dir, &["push", "-q", &remote, "--tags"])
            .await
    }
}

#[cfg(test)]
#[path = "git_tags_adapter_tests.rs"]
mod tests;
