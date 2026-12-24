use super::*;
use crate::clients::git::TestRepository;
use cyrano_domain::value_objects::ChangeKind::{Added, Deleted, Modified, Untracked};
use std::ops::Deref;

/// A repository and the adapter that changes it.
struct Repo {
    base: TestRepository,
    files: GitFilesAdapter,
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
            files: GitFilesAdapter::new(GitFilesAdapterDeps { git }),
            base,
        }
    }

    async fn new() -> Self {
        Self::of(TestRepository::new().await)
    }

    async fn versions(&self, path: &str) -> FileVersions {
        let dir = &self.dir;
        GetFileVersions::execute(&self.files, GetFileVersionsInput { dir, path })
            .await
            .unwrap()
    }

    /// The files with changes, and whether they are staged.
    async fn changes(&self) -> Vec<(String, ChangeKind, bool)> {
        let status = GetRepoStatus::execute(&self.files, &self.dir).await.unwrap();
        let changes = status.changes.into_iter();
        changes
            .map(|change| (change.path, change.kind, change.staged))
            .collect()
    }
}

#[tokio::test]
async fn reads_a_file_as_committed_and_as_it_is_now() {
    let repo = Repo::new().await;
    repo.write("a.txt", "one\ntwo\n");

    let versions = repo.versions("a.txt").await;

    assert_eq!(versions.head.as_deref(), Some("one\n"));
    assert_eq!(versions.worktree.as_deref(), Some("one\ntwo\n"));
}

#[tokio::test]
async fn a_file_deleted_from_the_index_is_not_in_it() {
    let repo = Repo::new().await;
    repo.run(&["rm", "-q", "a.txt"]).await;

    let versions = repo.versions("a.txt").await;

    assert_eq!(versions.head.as_deref(), Some("one\n"));
    assert_eq!((versions.index, versions.worktree), (None, None));
}

#[tokio::test]
async fn a_file_in_conflict_has_our_version_in_the_index() {
    let repo = Repo::new().await;
    repo.run(&["switch", "-qc", "theirs"]).await;
    for (branch, text) in [("theirs", "theirs\n"), ("main", "ours\n")] {
        repo.run(&["switch", "-q", branch]).await;
        repo.write("a.txt", text);
        repo.run(&["commit", "-qam", text.trim()]).await;
    }
    assert!(repo.git.run(&repo.dir, &["merge", "theirs"]).await.is_err());

    let versions = repo.versions("a.txt").await;

    assert_eq!(versions.index.as_deref(), Some("ours\n"));
    assert!(versions.worktree.unwrap().contains("<<<<<<<"));
}

#[tokio::test]
async fn a_binary_file_has_no_text_to_show() {
    let repo = Repo::new().await;
    repo.write("a.txt", "one\0two");

    let versions = repo.versions("a.txt").await;

    assert!(versions.binary);
    assert_eq!(
        (versions.head.as_deref(), versions.worktree),
        (Some("one\n"), None)
    );
}

#[tokio::test]
async fn files_are_staged_and_unstaged_with_or_without_commits() {
    for (base, kind) in [
        (TestRepository::new().await, Modified),
        (TestRepository::empty().await, Added),
    ] {
        let repo = Repo::of(base);
        repo.write("a.txt", "two\n");
        let paths = &["a.txt".to_string()];
        let dir = &repo.dir;

        StageFiles::execute(&repo.files, GitPaths { dir, paths })
            .await
            .unwrap();
        assert_eq!(repo.changes().await, [("a.txt".to_string(), kind, true)]);

        UnstageFiles::execute(&repo.files, GitPaths { dir, paths })
            .await
            .unwrap();
        let staged = repo.changes().await.iter().any(|(_, _, staged)| *staged);
        assert!(!staged, "{kind:?}");
    }
}

#[tokio::test]
async fn unstaging_a_renamed_file_leaves_nothing_staged() {
    let repo = Repo::new().await;
    repo.run(&["mv", "a.txt", "b with spaces.txt"]).await;
    let paths = &["b with spaces.txt".to_string()];
    let dir = &repo.dir;

    UnstageFiles::execute(&repo.files, GitPaths { dir, paths })
        .await
        .unwrap();

    assert_eq!(
        repo.changes().await,
        [
            ("a.txt".to_string(), Deleted, false),
            ("b with spaces.txt".to_string(), Untracked, false)
        ]
    );
}

#[tokio::test]
async fn discarding_leaves_the_files_asked_for_as_they_were() {
    let repo = Repo::new().await;
    for file in ["a.txt", "new.txt", "kept.txt"] {
        repo.write(file, "two\n");
    }
    let paths = &["a.txt".to_string(), "new.txt".to_string()];
    let dir = &repo.dir;

    DiscardFiles::execute(&repo.files, GitPaths { dir, paths })
        .await
        .unwrap();

    assert_eq!(repo.read("a.txt"), "one\n");
    assert_eq!(repo.changes().await, [("kept.txt".to_string(), Untracked, false)]);
}
