use super::*;
use crate::clients::git::TestRepository;
use cyrano_domain::value_objects::RepoOperation;
use std::ops::Deref;

/// A repository and the adapter that changes it.
struct Repo {
    base: TestRepository,
    operations: GitOperationsAdapter,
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
            operations: GitOperationsAdapter::new(GitOperationsAdapterDeps { git }),
            base,
        }
    }

    async fn new() -> Self {
        Self::of(TestRepository::new().await)
    }

    /// On `main`, with a `feature` branch that changed `a.txt` in another way.
    async fn with_conflict() -> Self {
        let repo = Self::new().await;
        repo.run(&["switch", "-qc", "feature"]).await;
        repo.commit("a.txt", "feature\n").await;
        repo.run(&["switch", "-q", "main"]).await;
        repo.commit("a.txt", "main\n").await;
        repo
    }

    /// Adds a remote and pushes `main` to it.
    async fn publish(&self, name: &str) -> String {
        let url = self.create_remote(name).await;
        self.run(&["push", "-qu", name, "main"]).await;
        url
    }

    async fn merge(&self, branch: &str) -> GitResult<()> {
        let dir = &self.dir;
        MergeBranch::execute(&self.operations, MergeBranchInput { dir, branch }).await
    }

    async fn go_on(&self, operation: RepoOperation) -> GitResult<()> {
        let dir = &self.dir;
        ContinueOperation::execute(&self.operations, ContinueOperationInput { dir, operation }).await
    }

    async fn pull(&self, rebase: bool) {
        let dir = &self.dir;
        PullBranch::execute(&self.operations, PullBranchInput { dir, rebase })
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn a_merge_joins_the_work_of_both_branches() {
    let repo = Repo::new().await;
    repo.run(&["switch", "-qc", "feature"]).await;
    repo.commit("a.txt", "feature\n").await;
    repo.run(&["switch", "-q", "main"]).await;
    repo.commit("b.txt", "b\n").await;

    repo.merge("feature").await.unwrap();

    assert_eq!(repo.read("a.txt"), "feature\n");
    assert_eq!(repo.read("b.txt"), "b\n");
}

#[tokio::test]
async fn a_merge_that_conflicts_waits_and_says_how_to_go_on() {
    let repo = Repo::with_conflict().await;

    let error = repo.merge("feature").await.unwrap_err().to_string();

    assert!(error.contains("stopped at a conflict"), "{error}");
    assert_eq!(repo.status().await.operation, Some(RepoOperation::Merge));
}

#[tokio::test]
async fn aborting_a_merge_leaves_the_branch_as_it_was() {
    let repo = Repo::with_conflict().await;
    repo.merge("feature").await.unwrap_err();

    AbortOperation::execute(
        &repo.operations,
        AbortOperationInput {
            dir: &repo.dir,
            operation: RepoOperation::Merge,
        },
    )
    .await
    .unwrap();

    assert_eq!(repo.read("a.txt"), "main\n");
    assert_eq!(repo.status().await.operation, None);
}

#[tokio::test]
async fn a_merge_goes_on_only_with_its_conflicts_resolved() {
    let repo = Repo::with_conflict().await;
    repo.merge("feature").await.unwrap_err();

    let error = repo.go_on(RepoOperation::Merge).await.unwrap_err().to_string();
    assert!(error.contains("some files still have conflicts"), "{error}");

    repo.stage("a.txt", "both\n").await;
    repo.go_on(RepoOperation::Merge).await.unwrap();
    assert_eq!(repo.status().await.operation, None);
}

#[tokio::test]
async fn a_rebase_that_conflicts_is_finished_the_same_way() {
    let repo = Repo::with_conflict().await;
    repo.run(&["switch", "-q", "feature"]).await;
    let (dir, onto) = (repo.dir.as_str(), "main");

    let error = RebaseBranch::execute(&repo.operations, RebaseBranchInput { dir, onto })
        .await
        .unwrap_err()
        .to_string();
    assert!(error.contains("stopped at a conflict"), "{error}");
    let status = repo.status().await;
    assert_eq!(
        (status.operation, status.branch),
        (Some(RepoOperation::Rebase), None)
    );

    repo.stage("a.txt", "rebased\n").await;
    repo.go_on(RepoOperation::Rebase).await.unwrap();
    let status = repo.status().await;
    assert_eq!(
        (status.operation, status.branch.as_deref()),
        (None, Some("feature"))
    );
}

#[tokio::test]
async fn pulls_from_a_branch_other_than_the_followed_one() {
    let repo = Repo::new().await;
    repo.publish("one").await;
    repo.run(&["switch", "-qc", "other"]).await;
    repo.commit("c.txt", "c\n").await;
    repo.run(&["push", "-q", "one", "other"]).await;
    repo.run(&["switch", "-q", "main"]).await;

    PullFrom::execute(
        &repo.operations,
        PullFromInput {
            dir: &repo.dir,
            branch: "one/other",
        },
    )
    .await
    .unwrap();

    assert_eq!(repo.read("c.txt"), "c\n");
}

#[tokio::test]
async fn pulling_joins_both_sides_by_merging_or_rebasing() {
    for (rebase, parents) in [(false, 2), (true, 1)] {
        let repo = Repo::new().await;
        let url = repo.publish("origin").await;
        repo.commit_elsewhere(&url).await;
        repo.commit("mine.txt", "mine\n").await;

        repo.pull(rebase).await;

        assert_eq!(repo.read("theirs.txt"), "theirs\n", "rebase: {rebase}");
        let last = repo.run(&["log", "-1", "--format=%P"]).await;
        assert_eq!(last.split_whitespace().count(), parents, "rebase: {rebase}");
    }
}
