use super::*;
use crate::clients::git::TestRepository;
use std::path::Path;

fn repositories(repo: &TestRepository) -> GitRepositoriesAdapter {
    let git = repo.git.clone();
    GitRepositoriesAdapter::new(GitRepositoriesAdapterDeps { git })
}

#[tokio::test]
async fn a_folder_is_a_repository_once_git_starts_one_there() {
    let repo = TestRepository::empty().await;
    let repositories = repositories(&repo);

    let inside = IsRepository::execute(&repositories, &repo.dir).await;
    let outside = IsRepository::execute(&repositories, &repo.beside("")).await;

    assert_eq!((inside, outside), (Ok(true), Ok(false)));
}

#[tokio::test]
async fn a_repository_has_commits_from_the_first_one() {
    let repo = TestRepository::empty().await;
    let repositories = repositories(&repo);

    assert_eq!(HasCommits::execute(&repositories, &repo.dir).await, Ok(false));
    repo.commit("a.txt", "one\n").await;
    assert_eq!(HasCommits::execute(&repositories, &repo.dir).await, Ok(true));
}

#[tokio::test]
async fn clones_into_the_folder_asked_for() {
    let repo = TestRepository::new().await;

    CloneRepository::execute(
        &repositories(&repo),
        CloneRepositoryInput {
            url: &repo.dir,
            parent: &repo.beside(""),
            folder: "copy",
        },
    )
    .await
    .unwrap();

    assert!(Path::new(&repo.beside("copy")).join("a.txt").exists());
}
