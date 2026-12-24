use super::*;
use crate::clients::git::TestRepository;
use std::ops::Deref;

/// A repository and the adapter that changes it.
struct Repo {
    base: TestRepository,
    branches: GitBranchesAdapter,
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
            branches: GitBranchesAdapter::new(GitBranchesAdapterDeps { git }),
            base,
        }
    }

    async fn new() -> Self {
        Self::of(TestRepository::new().await)
    }

    async fn branch_names(&self) -> Vec<String> {
        let branches = ListBranches::execute(&self.branches, &self.dir).await.unwrap();
        branches.into_iter().map(|branch| branch.name).collect()
    }

    /// With `topic`, which has a commit of its own, and `merged`, which has none.
    async fn with_branches() -> Self {
        let repo = Self::new().await;
        repo.run(&["branch", "merged"]).await;
        repo.run(&["switch", "-qc", "topic"]).await;
        repo.commit("b.txt", "topic\n").await;
        repo.run(&["switch", "-q", "main"]).await;
        repo
    }

    async fn delete(&self, branch: &str, force: bool) -> GitResult<Deletion> {
        let dir = &self.dir;
        DeleteBranch::execute(&self.branches, DeleteBranchInput { dir, branch, force }).await
    }

    async fn delete_merged(&self, branch: &str) -> GitResult<()> {
        let repo = &self.dir;
        DeleteMergedBranch::execute(&self.branches, DeleteMergedBranchInput { repo, branch }).await
    }

    async fn push(&self) -> GitResult<()> {
        PushBranch::execute(&self.branches, &self.dir).await
    }

    async fn force_push(&self) -> GitResult<()> {
        ForcePushBranch::execute(&self.branches, &self.dir).await
    }
}

#[tokio::test]
async fn lists_the_checked_out_branch_first_and_the_remote_ones_last() {
    let repo = Repo::new().await;
    repo.run(&["branch", "feature"]).await;
    repo.run(&["update-ref", "refs/remotes/origin/feature", "feature"])
        .await;
    repo.run(&[
        "symbolic-ref",
        "refs/remotes/origin/HEAD",
        "refs/remotes/origin/feature",
    ])
    .await;

    let branches = ListBranches::execute(&repo.branches, &repo.dir).await.unwrap();

    let seen: Vec<_> = branches
        .iter()
        .map(|branch| (branch.name.as_str(), branch.current, branch.remote))
        .collect();
    assert_eq!(
        seen,
        [
            ("main", true, false),
            ("feature", false, false),
            ("origin/feature", false, true)
        ]
    );
}

#[tokio::test]
async fn without_a_remote_the_default_branch_is_main() {
    let repo = Repo::new().await;
    repo.run(&["switch", "-qc", "feature"]).await;

    let branch = GetDefaultBranch::execute(&repo.branches, &repo.dir).await;

    assert_eq!(branch, Ok("main".to_string()));
}

#[tokio::test]
async fn a_branch_made_from_a_remote_one_follows_it() {
    let repo = Repo::new().await;
    repo.run(&["remote", "add", "origin", "https://host/x.git"]).await;
    repo.run(&["update-ref", "refs/remotes/origin/team/login", "main"])
        .await;

    CreateBranch::execute(
        &repo.branches,
        CreateBranchInput {
            dir: &repo.dir,
            branch: "team/login",
            track: Some("origin/team/login"),
            start: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(repo.status().await.upstream.as_deref(), Some("origin/team/login"));
}

#[tokio::test]
async fn a_new_branch_keeps_the_uncommitted_changes() {
    let repo = Repo::new().await;
    repo.write("wip.txt", "wip\n");

    CreateBranch::execute(
        &repo.branches,
        CreateBranchInput {
            dir: &repo.dir,
            branch: "fix",
            track: None,
            start: None,
        },
    )
    .await
    .unwrap();

    let status = repo.status().await;
    assert_eq!((status.branch.as_deref(), status.changes.len()), (Some("fix"), 1));
}

#[tokio::test]
async fn switches_to_another_branch_and_renames_it() {
    let repo = Repo::with_branches().await;
    let dir = repo.dir.as_str();

    SwitchBranch::execute(&repo.branches, SwitchBranchInput { dir, branch: "topic" })
        .await
        .unwrap();
    assert_eq!(repo.status().await.branch.as_deref(), Some("topic"));

    RenameBranch::execute(&repo.branches, RenameBranchInput { dir, name: "topic-2" })
        .await
        .unwrap();
    assert_eq!(repo.branch_names().await, ["topic-2", "main", "merged"]);
}

#[tokio::test]
async fn a_branch_with_its_own_commits_is_deleted_only_when_forced() {
    let repo = Repo::with_branches().await;

    assert_eq!(repo.delete("merged", false).await, Ok(Deletion::Done));
    assert_eq!(repo.delete("topic", false).await, Ok(Deletion::Kept));
    assert_eq!(repo.delete("topic", true).await, Ok(Deletion::Done));
    assert_eq!(repo.branch_names().await, ["main"]);
}

#[tokio::test]
async fn deleting_a_branch_that_does_not_exist_fails() {
    let repo = Repo::new().await;

    let error = repo.delete("gone", true).await.unwrap_err().to_string();

    assert!(error.contains("'gone' not found"), "{error}");
}

/// Deleting a session drops its branch only when nothing on it is new.
#[tokio::test]
async fn the_branch_of_a_session_is_dropped_only_when_merged() {
    let repo = Repo::with_branches().await;

    repo.delete_merged("merged").await.unwrap();
    let error = repo.delete_merged("topic").await.unwrap_err().to_string();

    assert!(error.contains("not fully merged"), "{error}");
    assert_eq!(repo.branch_names().await, ["main", "topic"]);
}

#[tokio::test]
async fn pushing_without_a_remote_says_how_to_add_one() {
    let repo = Repo::new().await;

    let error = repo.push().await.unwrap_err().to_string();

    assert!(error.contains("no remote to push to"), "{error}");
}

#[tokio::test]
async fn a_rewritten_branch_is_pushed_only_when_forced() {
    let repo = Repo::new().await;
    repo.create_remote("origin").await;
    repo.push().await.unwrap();
    repo.run(&["commit", "-q", "--amend", "-m", "mine"]).await;

    let error = repo.push().await.unwrap_err().to_string();
    assert!(error.contains("non-fast-forward"), "{error}");

    repo.force_push().await.unwrap();
    assert_eq!(repo.status().await.ahead, 0);
}

#[tokio::test]
async fn a_forced_push_does_not_drop_commits_that_were_never_looked_at() {
    let repo = Repo::new().await;
    let url = repo.create_remote("origin").await;
    repo.push().await.unwrap();
    repo.commit_elsewhere(&url).await;
    repo.run(&["fetch", "-q"]).await;
    repo.run(&["commit", "-q", "--amend", "-m", "mine"]).await;

    let error = repo.force_push().await.unwrap_err().to_string();
    assert!(error.contains("remote ref updated since checkout"), "{error}");

    repo.run(&["reset", "-q", "--hard", "origin/main"]).await;
    repo.run(&["commit", "-q", "--amend", "-m", "mine"]).await;
    repo.force_push().await.unwrap();
}

#[tokio::test]
async fn the_default_branch_is_the_one_the_remote_says_or_else_the_one_there_is() {
    let repo = Repo::new().await;
    repo.run(&["branch", "-m", "master"]).await;
    let branch = GetDefaultBranch::execute(&repo.branches, &repo.dir).await;
    assert_eq!(branch, Ok("master".to_string()));

    let head = "refs/remotes/origin/HEAD";
    repo.run(&["symbolic-ref", head, "refs/remotes/origin/develop"])
        .await;
    let branch = GetDefaultBranch::execute(&repo.branches, &repo.dir).await;
    assert_eq!(branch, Ok("develop".to_string()));
}
