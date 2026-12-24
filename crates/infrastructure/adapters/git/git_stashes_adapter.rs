use crate::clients::git::GitClient;
use async_trait::async_trait;
use cyrano_domain::entities::Stash;
use cyrano_domain::exceptions::{GitError, GitResult};
use cyrano_domain::ports::{
    ApplyStash, ApplyStashInput, ClearStashes, DropStash, DropStashInput, GetStashPatch, GetStashPatchInput,
    ListStashes, PopStash, PopStashInput, SaveStash, SaveStashInput,
};
use cyrano_domain::value_objects::StashScope;
use std::sync::Arc;
use time::OffsetDateTime;

/// What [`GitStashesAdapter`] needs.
pub struct GitStashesAdapterDeps {
    pub git: Arc<GitClient>,
}

/// Stashes.
pub struct GitStashesAdapter {
    deps: GitStashesAdapterDeps,
}

impl GitStashesAdapter {
    pub fn new(deps: GitStashesAdapterDeps) -> Self {
        Self { deps }
    }

    /// `stash@{n}`, which is how git takes a stash to pop or drop.
    async fn name_of(&self, dir: &str, id: &str) -> GitResult<String> {
        let position = ListStashes::execute(self, dir)
            .await?
            .iter()
            .position(|stash| stash.id == id);
        position
            .map(|position| format!("stash@{{{position}}}"))
            .ok_or_else(|| GitError::command_failed("this stash no longer exists"))
    }

    /// `subcommand` is `apply`, which keeps the stash, or `pop`, which drops it.
    async fn restore(&self, dir: &str, subcommand: &str, id: &str) -> GitResult<()> {
        let name = self.name_of(dir, id).await?;
        let Err(error) = self.deps.git.run(dir, &["stash", subcommand, &name]).await else {
            return Ok(());
        };
        let conflicts = self.deps.git.has_conflicts(dir).await?;
        Err(if conflicts {
            GitError::command_failed(
                "the stash conflicts with your files. Resolve the files marked with !, then \
                 delete the stash: it is kept until you do",
            )
        } else {
            error
        })
    }

    fn parse_stash(line: &str) -> Option<Stash> {
        let mut parts = line.splitn(3, '\u{1f}');
        Some(Stash {
            id: parts.next()?.into(),
            time: OffsetDateTime::from_unix_timestamp(parts.next()?.parse().ok()?).ok()?,
            message: parts.next()?.into(),
        })
    }
}

#[async_trait]
impl SaveStash for GitStashesAdapter {
    async fn execute<'a>(&self, input: SaveStashInput<'a>) -> GitResult<()> {
        let SaveStashInput { dir, message, scope } = input;
        let mut args = vec!["stash", "push", "-q"];
        match scope {
            StashScope::Tracked => {}
            StashScope::All => args.push("--include-untracked"),
            StashScope::Staged => args.push("--staged"),
        }
        if let Some(message) = message {
            args.extend(["-m", message]);
        }
        self.deps.git.run_quiet(dir, &args).await
    }
}

#[async_trait]
impl ListStashes for GitStashesAdapter {
    async fn execute(&self, dir: &str) -> GitResult<Vec<Stash>> {
        let format = "--format=%H%x1f%ct%x1f%gs";
        let raw = self.deps.git.run(dir, &["stash", "list", format]).await?;
        Ok(raw.lines().filter_map(Self::parse_stash).collect())
    }
}

#[async_trait]
impl PopStash for GitStashesAdapter {
    async fn execute<'a>(&self, input: PopStashInput<'a>) -> GitResult<()> {
        self.restore(input.dir, "pop", input.id).await
    }
}

#[async_trait]
impl ApplyStash for GitStashesAdapter {
    async fn execute<'a>(&self, input: ApplyStashInput<'a>) -> GitResult<()> {
        self.restore(input.dir, "apply", input.id).await
    }
}

#[async_trait]
impl DropStash for GitStashesAdapter {
    async fn execute<'a>(&self, input: DropStashInput<'a>) -> GitResult<()> {
        let DropStashInput { dir, id } = input;
        let name = self.name_of(dir, id).await?;
        self.deps
            .git
            .run_quiet(dir, &["stash", "drop", "-q", &name])
            .await
    }
}

#[async_trait]
impl ClearStashes for GitStashesAdapter {
    async fn execute(&self, dir: &str) -> GitResult<()> {
        self.deps.git.run_quiet(dir, &["stash", "clear"]).await
    }
}

#[async_trait]
impl GetStashPatch for GitStashesAdapter {
    async fn execute<'a>(&self, input: GetStashPatchInput<'a>) -> GitResult<String> {
        let args = [
            "-c",
            "core.quotePath=false",
            "stash",
            "show",
            "--patch",
            "--include-untracked",
            "--no-renames",
            "--no-color",
            "--no-ext-diff",
            input.id,
        ];
        self.deps.git.run(input.dir, &args).await
    }
}

#[cfg(test)]
#[path = "git_stashes_adapter_tests.rs"]
mod tests;
