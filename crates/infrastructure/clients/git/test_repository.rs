use super::GitClient;
use cyrano_domain::entities::RepoStatus;
use std::path::Path;
use std::sync::Arc;
use tempfile::TempDir;

/// A repository in a temporary folder, for the tests of what uses git.
pub(crate) struct TestRepository {
    folder: TempDir,
    pub git: Arc<GitClient>,
    pub dir: String,
}

impl TestRepository {
    /// Without commits, on `main`.
    pub async fn empty() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let repository = Self {
            dir: folder.path().join("repo").to_string_lossy().into_owned(),
            git: Arc::new(GitClient::new()),
            folder,
        };
        std::fs::create_dir(&repository.dir).unwrap();
        repository.run(&["init", "-q", "-b", "main"]).await;
        let config = Path::new(&repository.dir).join(".git/config");
        let mut text = std::fs::read_to_string(&config).unwrap();
        text.push_str("[user]\n\tname = T\n\temail = t@example.com\n");
        std::fs::write(config, text).unwrap();
        repository
    }

    /// With `a.txt` committed.
    pub async fn new() -> Self {
        let repository = Self::empty().await;
        repository.commit("a.txt", "one\n").await;
        repository
    }

    pub async fn run(&self, args: &[&str]) -> String {
        self.git.run(&self.dir, args).await.unwrap()
    }

    /// A path beside the repository.
    pub fn beside(&self, name: &str) -> String {
        self.folder.path().join(name).to_string_lossy().into_owned()
    }

    pub fn write(&self, file: &str, text: &str) {
        std::fs::write(Path::new(&self.dir).join(file), text).unwrap();
    }

    pub fn read(&self, file: &str) -> String {
        let text = std::fs::read_to_string(Path::new(&self.dir).join(file)).unwrap();
        text.replace("\r\n", "\n")
    }

    pub async fn stage(&self, file: &str, text: &str) {
        self.write(file, text);
        self.run(&["add", file]).await;
    }

    /// The message is the text.
    pub async fn commit(&self, file: &str, text: &str) {
        self.stage(file, text).await;
        self.run(&["commit", "-qm", text.trim()]).await;
    }

    pub async fn status(&self) -> RepoStatus {
        self.git.status(&self.dir).await.unwrap()
    }

    /// A bare repository, added as a remote and with nothing in it yet.
    pub async fn create_remote(&self, name: &str) -> String {
        let url = self.beside(&format!("{}.git", name.replace('/', "-")));
        self.run(&["init", "-q", "--bare", "-b", "main", &url]).await;
        self.run(&["remote", "add", name, &url]).await;
        url
    }

    /// Someone else's commit, with `theirs.txt`, on the `main` of the remote at `url`.
    pub async fn commit_elsewhere(&self, url: &str) {
        let clone = self.beside("elsewhere");
        self.run(&["clone", "-q", url, &clone]).await;
        std::fs::write(Path::new(&clone).join("theirs.txt"), "theirs\n").unwrap();
        let author = ["-c", "user.name=O", "-c", "user.email=o@example.com"];
        let commit = [&author[..], &["commit", "-qm", "theirs"]].concat();
        for args in [&["add", "."][..], &commit, &["push", "-q"]] {
            self.git.run(&clone, args).await.unwrap();
        }
    }
}
