use super::*;
use crate::clients::git::TestRepository;
use std::ops::Deref;

const CHECKPOINT: &str = "s/m1";

/// A repository and the adapter that changes it.
struct Repo {
    base: TestRepository,
    checkpoints: GitCheckpointsAdapter,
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
            checkpoints: GitCheckpointsAdapter::new(GitCheckpointsAdapterDeps { git }),
            base,
        }
    }

    /// With a checkpoint of work in progress: `a.txt` edited and staged, and an untracked
    /// `notes.txt`.
    async fn new() -> Self {
        let repo = Self::of(TestRepository::new().await);
        repo.stage("a.txt", "two\n").await;
        repo.write("notes.txt", "keep\n");
        repo.save(CHECKPOINT).await;
        repo
    }

    async fn save(&self, name: &str) {
        let dir = &self.dir;
        SaveCheckpoint::execute(&self.checkpoints, SaveCheckpointInput { dir, name })
            .await
            .unwrap();
    }

    async fn restore_files(&self, dir: &str, paths: &[&str]) -> GitResult<()> {
        let paths: Vec<_> = paths.iter().map(|path| path.to_string()).collect();
        let input = RestoreCheckpointFilesInput {
            dir,
            name: CHECKPOINT,
            paths: &paths,
        };
        RestoreCheckpointFiles::execute(&self.checkpoints, input).await
    }

    /// The files that changed since `CHECKPOINT`.
    async fn changes(&self, dir: &str, to: Option<&str>) -> Vec<String> {
        let from = CHECKPOINT;
        ListCheckpointChanges::execute(&self.checkpoints, ListCheckpointChangesInput { dir, from, to })
            .await
            .unwrap()
    }

    async fn restore(&self, dir: &str, name: &str) -> GitResult<bool> {
        RestoreCheckpoint::execute(&self.checkpoints, RestoreCheckpointInput { dir, name }).await
    }

    async fn has(&self, name: &str) -> bool {
        let dir = &self.dir;
        HasCheckpoint::execute(&self.checkpoints, HasCheckpointInput { dir, name })
            .await
            .unwrap()
    }
}

fn read(dir: &str, file: &str) -> Option<String> {
    std::fs::read_to_string(Path::new(dir).join(file)).ok()
}

#[tokio::test]
async fn saving_a_checkpoint_touches_nothing() {
    let repo = Repo::new().await;

    let changes = repo.status().await.changes;

    let seen: Vec<_> = changes
        .iter()
        .map(|change| (change.path.as_str(), change.staged))
        .collect();
    assert_eq!(seen, [("a.txt", true), ("notes.txt", false)]);
}

#[tokio::test]
async fn restoring_undoes_edits_new_files_and_deletions() {
    let repo = Repo::new().await;
    repo.write("a.txt", "three\n");
    repo.write("new.txt", "agent\n");
    std::fs::remove_file(Path::new(&repo.dir).join("notes.txt")).unwrap();

    assert!(repo.restore(&repo.dir, CHECKPOINT).await.unwrap());

    for (file, expected) in [
        ("a.txt", Some("two\n")),
        ("notes.txt", Some("keep\n")),
        ("new.txt", None),
    ] {
        assert_eq!(read(&repo.dir, file).as_deref(), expected, "{file}");
    }
}

#[tokio::test]
async fn a_checkpoint_that_does_not_exist_restores_nothing() {
    let repo = Repo::new().await;
    repo.write("a.txt", "three\n");

    let restored = repo.restore(&repo.dir, "s/missing").await;

    assert_eq!(restored, Ok(false));
    assert_eq!(read(&repo.dir, "a.txt").as_deref(), Some("three\n"));
}

#[tokio::test]
async fn a_fork_starts_from_the_checkpoints_commit_and_gets_its_files() {
    let repo = Repo::new().await;
    let fork = repo.beside("fork");
    let start = format!("{}^", GitCheckpointsAdapter::reference(CHECKPOINT));
    repo.run(&["worktree", "add", "-q", "-b", "agent/fork", &fork, &start])
        .await;

    assert!(repo.restore(&fork, CHECKPOINT).await.unwrap());

    assert_eq!(read(&fork, "a.txt").as_deref(), Some("two\n"));
    assert_eq!(read(&fork, "notes.txt").as_deref(), Some("keep\n"));
}

/// So they work for whoever has not told git who they are.
#[tokio::test]
async fn a_checkpoint_is_by_the_app() {
    let repo = Repo::new().await;

    let reference = GitCheckpointsAdapter::reference(CHECKPOINT);
    let author = repo.run(&["log", "-1", "--format=%an %cn", &reference]).await;

    assert_eq!(author.trim(), "Cyrano Cyrano");
}

#[tokio::test]
async fn the_checkpoints_of_a_session_are_deleted_by_their_prefix() {
    let repo = Repo::new().await;
    let (dir, name) = (&repo.dir, "other/m1");
    repo.save(name).await;

    let prefix = "s/";
    DeleteCheckpoints::execute(&repo.checkpoints, DeleteCheckpointsInput { dir, prefix })
        .await
        .unwrap();

    assert_eq!((repo.has(CHECKPOINT).await, repo.has(name).await), (false, true));
}

// ---- only some files

#[tokio::test]
async fn restoring_some_files_leaves_the_others_as_they_are() {
    let repo = Repo::new().await;
    repo.stage("a.txt", "three\n").await;
    repo.stage("new.txt", "agent\n").await;
    repo.write("notes.txt", "mine\n");
    repo.stage("mine.txt", "mine\n").await;

    repo.restore_files(&repo.dir, &["a.txt", "new.txt"])
        .await
        .unwrap();

    for (file, expected) in [
        ("a.txt", Some("two\n")),
        ("new.txt", None),
        ("notes.txt", Some("mine\n")),
        ("mine.txt", Some("mine\n")),
    ] {
        assert_eq!(read(&repo.dir, file).as_deref(), expected, "{file}");
    }
    let changes = repo.status().await.changes;
    let staged: Vec<_> = changes.iter().filter(|change| change.staged).collect();
    assert_eq!(staged.len(), 1, "{staged:?}");
    assert_eq!(staged[0].path, "mine.txt");
}

#[tokio::test]
async fn restoring_no_files_touches_nothing() {
    let repo = Repo::new().await;
    repo.stage("a.txt", "three\n").await;

    repo.restore_files(&repo.dir, &[]).await.unwrap();

    assert_eq!(read(&repo.dir, "a.txt").as_deref(), Some("three\n"));
    assert!(repo.status().await.changes.iter().any(|change| change.staged));
}

/// Also when their name means something to git, and from a folder inside the repository.
#[tokio::test]
async fn files_are_restored_and_listed_by_their_exact_name() {
    let repo = Repo::of(TestRepository::new().await);
    std::fs::create_dir(Path::new(&repo.dir).join("src")).unwrap();
    for file in ["src/[id].ts", "src/i.ts", "src/año nuevo.ts"] {
        repo.write(file, "one\n");
    }
    repo.save(CHECKPOINT).await;
    for file in ["src/[id].ts", "src/i.ts", "src/año nuevo.ts"] {
        repo.write(file, "two\n");
    }
    let src = format!("{}/src", repo.dir);

    repo.restore_files(&src, &["src/[id].ts", "src/año nuevo.ts"])
        .await
        .unwrap();

    assert_eq!(read(&src, "[id].ts").as_deref(), Some("one\n"));
    assert_eq!(read(&src, "año nuevo.ts").as_deref(), Some("one\n"));
    assert_eq!(repo.changes(&src, None).await, ["src/i.ts"]);
}

#[tokio::test]
async fn files_are_restored_before_the_first_commit() {
    let repo = Repo::of(TestRepository::empty().await);
    repo.write("a.txt", "one\n");
    repo.save(CHECKPOINT).await;
    repo.write("a.txt", "two\n");

    repo.restore_files(&repo.dir, &["a.txt"]).await.unwrap();

    assert_eq!(read(&repo.dir, "a.txt").as_deref(), Some("one\n"));
}

#[tokio::test]
async fn the_changes_go_up_to_another_checkpoint_or_to_now() {
    let repo = Repo::new().await;
    repo.write("a.txt", "three\n");
    std::fs::remove_file(Path::new(&repo.dir).join("notes.txt")).unwrap();
    repo.save("s/m1-after").await;
    repo.write("new.txt", "mine\n");

    let by_then = repo.changes(&repo.dir, Some("s/m1-after")).await;
    let by_now = repo.changes(&repo.dir, None).await;

    assert_eq!(by_then, ["a.txt", "notes.txt"]);
    assert_eq!(by_now, ["a.txt", "new.txt", "notes.txt"]);
}

#[tokio::test]
async fn the_checkpoints_of_a_session_are_listed_by_their_prefix() {
    let repo = Repo::new().await;
    repo.save("s/m1-after").await;
    repo.save("other/m1").await;
    let (dir, prefix) = (&repo.dir, "s/");

    let names = ListCheckpoints::execute(&repo.checkpoints, ListCheckpointsInput { dir, prefix }).await;

    assert_eq!(names, Ok(vec!["s/m1".to_string(), "s/m1-after".to_string()]));
}

#[tokio::test]
async fn a_folder_without_git_has_no_checkpoints() {
    let folder = tempfile::tempdir().unwrap();
    let repo = Repo::new().await;
    let (dir, prefix) = (&folder.path().to_string_lossy().into_owned(), "s/");

    let names = ListCheckpoints::execute(&repo.checkpoints, ListCheckpointsInput { dir, prefix }).await;

    assert_eq!(names, Ok(Vec::new()));
}
