use super::*;
use crate::clients::git::TestRepository;
use std::ops::Deref;

/// A repository and the adapter that changes it.
struct Repo {
    base: TestRepository,
    remotes: GitRemotesAdapter,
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
            remotes: GitRemotesAdapter::new(GitRemotesAdapterDeps { git }),
            base,
        }
    }

    async fn new() -> Self {
        Self::of(TestRepository::new().await)
    }

    async fn fetch(&self, scope: FetchScope) -> GitResult<()> {
        let (dir, scope) = (&self.dir, &scope);
        FetchRemote::execute(&self.remotes, FetchRemoteInput { dir, scope }).await
    }

    async fn push_to(&self, remote: &str) {
        let dir = &self.dir;
        PushToRemote::execute(&self.remotes, PushToRemoteInput { dir, remote })
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn fetching_without_a_remote_says_how_to_add_one() {
    let repo = Repo::new().await;

    let error = repo.fetch(FetchScope::Upstream).await.unwrap_err();

    assert!(
        error.to_string().contains("This repository has no remote"),
        "{error}"
    );
}

#[tokio::test]
async fn fetching_shows_how_far_behind_the_branch_is() {
    let repo = Repo::new().await;
    let url = repo.create_remote("one").await;
    repo.push_to("one").await;
    repo.commit_elsewhere(&url).await;

    for scope in [
        FetchScope::Upstream,
        FetchScope::Pruned,
        FetchScope::All,
        FetchScope::Remote("one".into()),
    ] {
        // As before anything was fetched.
        repo.run(&["update-ref", "refs/remotes/one/main", "main"]).await;
        repo.fetch(scope.clone()).await.unwrap();
        assert_eq!(repo.status().await.behind, 1, "{scope:?}");
    }
}

#[tokio::test]
async fn a_branch_is_published_to_the_remote_picked() {
    let repo = Repo::new().await;
    let url = repo.beside("two.git");
    repo.create_remote("one").await;
    repo.run(&["init", "-q", "--bare", &url]).await;
    CreateRemote::execute(
        &repo.remotes,
        CreateRemoteInput {
            dir: &repo.dir,
            name: "team/two",
            url: &url,
        },
    )
    .await
    .unwrap();

    repo.push_to("team/two").await;

    assert_eq!(repo.status().await.upstream.as_deref(), Some("team/two/main"));
    let remotes = ListRemotes::execute(&repo.remotes, &repo.dir).await.unwrap();
    let names: Vec<_> = remotes.iter().map(|remote| remote.name.as_str()).collect();
    assert_eq!(names, ["one", "team/two"]);
}

#[tokio::test]
async fn deletes_a_branch_of_a_remote_whose_name_has_a_slash() {
    let repo = Repo::new().await;
    repo.create_remote("team/two").await;
    repo.run(&["switch", "-qc", "other"]).await;
    repo.push_to("team/two").await;

    DeleteRemoteBranch::execute(
        &repo.remotes,
        DeleteRemoteBranchInput {
            dir: &repo.dir,
            branch: "team/two/other",
        },
    )
    .await
    .unwrap();

    assert_eq!(repo.run(&["ls-remote", "--heads", "team/two"]).await, "");
    assert_eq!(repo.run(&["branch", "--remotes"]).await, "");
}

#[tokio::test]
async fn a_remote_is_listed_without_its_credentials_until_it_is_removed() {
    let repo = Repo::new().await;
    let (dir, name) = (repo.dir.as_str(), "origin");
    let url = "https://me:secret@host/x.git";
    CreateRemote::execute(&repo.remotes, CreateRemoteInput { dir, name, url })
        .await
        .unwrap();
    let remotes = ListRemotes::execute(&repo.remotes, dir).await;
    let masked = Remote {
        name: name.into(),
        url: "https://***@host/x.git".into(),
    };
    assert_eq!(remotes, Ok(vec![masked]));

    DeleteRemote::execute(&repo.remotes, DeleteRemoteInput { dir, name })
        .await
        .unwrap();
    assert_eq!(ListRemotes::execute(&repo.remotes, dir).await, Ok(vec![]));
}
