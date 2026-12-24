use super::*;
use crate::clients::git::TestRepository;
use std::ops::Deref;

/// A repository and the adapter that changes it.
struct Repo {
    base: TestRepository,
    commits: GitCommitsAdapter,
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
            commits: GitCommitsAdapter::new(GitCommitsAdapterDeps { git }),
            base,
        }
    }

    async fn create(&self, message: &str, signoff: bool) -> Commit {
        let input = CreateCommitInput {
            dir: &self.dir,
            message,
            signoff,
        };
        CreateCommit::execute(&self.commits, input).await.unwrap()
    }

    async fn log(&self) -> Vec<Commit> {
        let (dir, limit) = (&self.dir, 10);
        GetCommitLog::execute(&self.commits, GetCommitLogInput { dir, limit })
            .await
            .unwrap()
    }

    /// With `a.txt` staged and then committed.
    async fn with_commit(message: &str, signoff: bool) -> (Self, Commit) {
        let repo = Self::of(TestRepository::empty().await);
        repo.stage("a.txt", "one\n").await;
        let commit = repo.create(message, signoff).await;
        (repo, commit)
    }
}

#[tokio::test]
async fn a_repository_without_commits_has_an_empty_log() {
    let repo = Repo::of(TestRepository::empty().await);

    assert!(repo.log().await.is_empty());
}

#[tokio::test]
async fn a_commit_comes_back_with_its_summary_and_branch() {
    let (_repo, commit) = Repo::with_commit("first", false).await;

    assert_eq!(commit.summary, "first");
    assert!(commit.refs.iter().any(|name| name == "main"), "{:?}", commit.refs);
}

#[tokio::test]
async fn signing_off_adds_who_the_commit_is_by() {
    let (repo, _) = Repo::with_commit("first", true).await;

    let body = repo.run(&["log", "-1", "--format=%B"]).await;

    assert!(body.contains("Signed-off-by: T <t@example.com>"), "{body}");
}

#[tokio::test]
async fn amending_adds_what_is_staged_with_or_without_a_new_message() {
    let (repo, _) = Repo::with_commit("first", false).await;
    repo.stage("b.txt", "b\n").await;

    for (message, summary) in [(None, "first"), (Some("start"), "start")] {
        let dir = &repo.dir;
        let commit = AmendCommit::execute(&repo.commits, AmendCommitInput { dir, message })
            .await
            .unwrap();
        assert_eq!(commit.summary, summary, "{message:?}");
    }

    assert_eq!(repo.log().await.len(), 1);
    assert_eq!(repo.run(&["ls-files"]).await, "a.txt\nb.txt\n");
}

#[tokio::test]
async fn undoing_a_commit_gives_its_message_back_and_leaves_its_changes_staged() {
    let (repo, _) = Repo::with_commit("first", false).await;
    repo.stage("a.txt", "two\n").await;
    repo.run(&["commit", "-qm", "second\n\nwith a body"]).await;

    let message = UndoCommit::execute(&repo.commits, &repo.dir).await.unwrap();

    assert_eq!(message, "second\n\nwith a body");
    let changes = repo.status().await.changes;
    assert!(changes.len() == 1 && changes[0].staged, "{changes:?}");
}

#[tokio::test]
async fn the_first_commit_cannot_be_undone() {
    let (repo, _) = Repo::with_commit("first", false).await;

    let error = UndoCommit::execute(&repo.commits, &repo.dir).await.unwrap_err();

    assert_eq!(
        error,
        GitError::command_failed("there is no earlier commit to go back to")
    );
}
