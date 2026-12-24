use super::*;
use crate::clients::git::TestRepository;
use std::ops::Deref;
use std::path::Path;

/// A repository and the adapter that changes it.
struct Repo {
    base: TestRepository,
    worktrees: GitWorktreesAdapter,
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
            worktrees: GitWorktreesAdapter::new(GitWorktreesAdapterDeps { git }),
            base,
        }
    }

    async fn new() -> Self {
        Self::of(TestRepository::new().await)
    }

    /// With a worktree at `path`, on `branch`.
    async fn with_worktree(branch: &str) -> (Self, String) {
        let repo = Self::new().await;
        let path = repo.beside("worktree");
        repo.add(&path, branch, None).await;
        (repo, path)
    }

    async fn add(&self, path: &str, branch: &str, start: Option<&str>) {
        let input = CreateWorktreeInput {
            repo: &self.dir,
            path,
            branch,
            start,
        };
        CreateWorktree::execute(&self.worktrees, input).await.unwrap();
    }

    async fn delete(&self, path: &str, force: bool) -> GitResult<()> {
        let repo = &self.dir;
        DeleteWorktree::execute(&self.worktrees, DeleteWorktreeInput { repo, path, force }).await
    }

    async fn list(&self) -> Vec<Worktree> {
        ListWorktrees::execute(&self.worktrees, &self.dir).await.unwrap()
    }
}

#[tokio::test]
async fn a_worktree_is_listed_after_the_main_one_with_its_branch() {
    let (repo, _) = Repo::with_worktree("side").await;

    let worktrees = repo.list().await;

    let seen: Vec<_> = worktrees
        .iter()
        .map(|worktree| (worktree.branch.as_deref(), worktree.main))
        .collect();
    assert_eq!(seen, [(Some("main"), true), (Some("side"), false)]);
}

#[tokio::test]
async fn a_worktree_can_start_from_another_branch() {
    let repo = Repo::new().await;
    repo.run(&["switch", "-qc", "feature"]).await;
    repo.commit("b.txt", "feature\n").await;
    repo.run(&["switch", "-q", "main"]).await;
    let path = repo.beside("worktree");

    repo.add(&path, "agent/x", Some("feature")).await;

    assert!(Path::new(&path).join("b.txt").exists());
}

#[tokio::test]
async fn a_worktree_that_starts_from_a_remote_branch_does_not_follow_it() {
    let repo = Repo::new().await;
    repo.run(&["remote", "add", "origin", "https://host/x.git"]).await;
    repo.run(&["update-ref", "refs/remotes/origin/feature", "main"])
        .await;
    let path = repo.beside("worktree");

    repo.add(&path, "agent/x", Some("origin/feature")).await;

    let status = repo.git.status(&path).await.unwrap();
    assert_eq!(status.branch.as_deref(), Some("agent/x"));
    assert_eq!(status.upstream, None);
}

#[tokio::test]
async fn removing_a_worktree_keeps_its_branch_for_another_one() {
    let (repo, path) = Repo::with_worktree("agent/x").await;

    repo.delete(&path, false).await.unwrap();
    assert!(!Path::new(&path).exists());

    repo.add(&path, "agent/x", None).await;
    assert_eq!(repo.list().await[1].branch.as_deref(), Some("agent/x"));
}

#[tokio::test]
async fn a_worktree_whose_folder_was_deleted_can_be_made_again_with_its_commits() {
    let (repo, path) = Repo::with_worktree("agent/x").await;
    std::fs::write(Path::new(&path).join("b.txt"), "agent\n").unwrap();
    repo.git.run(&path, &["add", "b.txt"]).await.unwrap();
    repo.git.run(&path, &["commit", "-qm", "work"]).await.unwrap();
    std::fs::remove_dir_all(&path).unwrap();

    repo.add(&path, "agent/x", None).await;

    assert!(Path::new(&path).join("b.txt").exists());
    assert_eq!(repo.list().await.len(), 2);
}

#[tokio::test]
async fn a_worktree_with_uncommitted_work_is_removed_only_when_forced() {
    let (repo, path) = Repo::with_worktree("agent/x").await;
    std::fs::write(Path::new(&path).join("dirty.txt"), "wip\n").unwrap();

    let error = repo.delete(&path, false).await.unwrap_err().to_string();
    assert!(error.contains("contains modified or untracked files"), "{error}");
    assert!(Path::new(&path).exists());

    repo.delete(&path, true).await.unwrap();
    assert!(!Path::new(&path).exists());
}

#[tokio::test]
async fn forcing_a_worktree_whose_folder_is_gone_drops_gits_record_of_it() {
    let (repo, path) = Repo::with_worktree("agent/x").await;
    std::fs::remove_dir_all(&path).unwrap();

    for attempt in ["with its record", "with nothing left"] {
        repo.delete(&path, true)
            .await
            .unwrap_or_else(|error| panic!("{attempt}: {error}"));
    }

    assert_eq!(repo.list().await.len(), 1);
}
