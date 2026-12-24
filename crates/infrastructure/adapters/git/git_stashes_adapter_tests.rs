use super::*;
use crate::clients::git::TestRepository;
use std::ops::Deref;

/// A repository and the adapter that changes it.
struct Repo {
    base: TestRepository,
    stashes: GitStashesAdapter,
}

impl Deref for Repo {
    type Target = TestRepository;

    fn deref(&self) -> &TestRepository {
        &self.base
    }
}

impl Repo {
    fn of(base: TestRepository) -> Self {
        let git = base.git.clone();
        Self {
            stashes: GitStashesAdapter::new(GitStashesAdapterDeps { git }),
            base,
        }
    }

    async fn new() -> Self {
        Self::of(TestRepository::new().await)
    }

    async fn stash(&self, message: Option<&str>, scope: StashScope) {
        let dir = &self.dir;
        SaveStash::execute(&self.stashes, SaveStashInput { dir, message, scope })
            .await
            .unwrap();
    }

    async fn list(&self) -> Vec<Stash> {
        ListStashes::execute(&self.stashes, &self.dir).await.unwrap()
    }

    async fn pop(&self, id: &str) -> GitResult<()> {
        let dir = &self.dir;
        PopStash::execute(&self.stashes, PopStashInput { dir, id }).await
    }

    async fn delete(&self, id: &str) -> GitResult<()> {
        let dir = &self.dir;
        DropStash::execute(&self.stashes, DropStashInput { dir, id }).await
    }

    /// With an untracked `new.txt` stashed, and its id.
    async fn with_stash() -> (Self, String) {
        let repo = Self::new().await;
        repo.write("new.txt", "new\n");
        repo.stash(Some("half done"), StashScope::All).await;
        let id = repo.list().await[0].id.clone();
        (repo, id)
    }
}

#[tokio::test]
async fn a_stash_keeps_its_id_as_others_come_and_go() {
    let (repo, id) = Repo::with_stash().await;
    repo.write("a.txt", "two\n");
    repo.stash(None, StashScope::All).await;
    let stashes = repo.list().await;
    assert_eq!(stashes.len(), 2);
    assert_eq!(
        (stashes[1].id.as_str(), stashes[1].message.as_str()),
        (id.as_str(), "On main: half done")
    );

    repo.delete(&stashes[0].id).await.unwrap();
    repo.pop(&id).await.unwrap();

    assert_eq!(repo.read("new.txt"), "new\n");
    assert!(repo.list().await.is_empty());
}

#[tokio::test]
async fn a_stash_that_is_gone_cannot_be_dropped() {
    let (repo, id) = Repo::with_stash().await;
    repo.delete(&id).await.unwrap();

    let error = repo.delete(&id).await.unwrap_err();

    assert_eq!(error, GitError::command_failed("this stash no longer exists"));
}

#[tokio::test]
async fn a_stash_that_conflicts_is_kept_and_says_so() {
    let repo = Repo::new().await;
    repo.write("a.txt", "stashed\n");
    repo.stash(None, StashScope::All).await;
    repo.commit("a.txt", "other\n").await;
    let id = &repo.list().await[0].id;

    let error = repo.pop(id).await.unwrap_err().to_string();

    assert!(error.contains("the stash conflicts with your files"), "{error}");
    assert_eq!(repo.list().await.len(), 1);
}

#[tokio::test]
async fn each_kind_of_stash_takes_its_own_files() {
    let repo = Repo::new().await;
    repo.commit("b.txt", "b\n").await;
    repo.write("a.txt", "staged\n");
    repo.run(&["add", "a.txt"]).await;
    repo.write("b.txt", "unstaged\n");
    repo.write("new.txt", "new\n");

    for (scope, left) in [
        (StashScope::Staged, 2),
        (StashScope::Tracked, 1),
        (StashScope::All, 0),
    ] {
        repo.stash(None, scope).await;
        assert_eq!(repo.status().await.changes.len(), left, "{scope:?}");
    }
}

#[tokio::test]
async fn the_patch_of_a_stash_has_its_untracked_files() {
    let (repo, id) = Repo::with_stash().await;
    let (dir, id) = (repo.dir.as_str(), id.as_str());

    let patch = GetStashPatch::execute(&repo.stashes, GetStashPatchInput { dir, id })
        .await
        .unwrap();

    assert!(
        patch.contains("diff --git a/new.txt b/new.txt") && patch.contains("+new"),
        "{patch}"
    );
}

#[tokio::test]
async fn applying_a_stash_keeps_it() {
    let (repo, id) = Repo::with_stash().await;

    let (dir, id) = (repo.dir.as_str(), id.as_str());
    ApplyStash::execute(&repo.stashes, ApplyStashInput { dir, id })
        .await
        .unwrap();

    assert_eq!(repo.read("new.txt"), "new\n");
    assert_eq!(repo.list().await.len(), 1);
}

#[tokio::test]
async fn clearing_drops_every_stash() {
    let (repo, _) = Repo::with_stash().await;
    repo.write("a.txt", "two\n");
    repo.stash(None, StashScope::All).await;

    ClearStashes::execute(&repo.stashes, &repo.dir).await.unwrap();

    assert!(repo.list().await.is_empty());
}
