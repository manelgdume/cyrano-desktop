use super::*;
use crate::clients::git::TestRepository;

#[tokio::test]
async fn a_command_that_fails_is_listed_with_what_it_said() {
    let repo = TestRepository::empty().await;

    let error = repo
        .git
        .run(&repo.dir, &["commit", "-m", "empty"])
        .await
        .unwrap_err()
        .to_string();

    // Git says this one on stdout.
    assert!(error.contains("nothing to commit"), "{error}");
    let records = repo.git.records();
    let last = records.last().unwrap();
    assert_eq!((last.command.as_str(), last.ok), ("git commit -m empty", false));
    assert!(last.output.contains("nothing to commit"), "{}", last.output);
}

#[tokio::test]
async fn every_line_of_an_untracked_file_is_an_added_one() {
    let repo = TestRepository::empty().await;
    repo.write("a.txt", "one\n");

    let changes = repo.status().await.changes;

    assert_eq!((changes[0].kind, changes[0].added), (ChangeKind::Untracked, 1));
}

#[tokio::test]
async fn counts_the_lines_changed_in_a_tracked_file() {
    let repo = TestRepository::new().await;
    repo.write("a.txt", "one\ntwo\n");

    let changes = repo.status().await.changes;

    assert_eq!((changes[0].added, changes[0].removed), (1, 0));
}

#[tokio::test]
async fn without_an_origin_the_first_remote_is_the_default() {
    let repo = TestRepository::new().await;
    for name in ["one", "team/two"] {
        repo.run(&["remote", "add", name, "https://host/x.git"]).await;
    }

    let remote = repo.git.default_remote(&repo.dir).await.unwrap();

    assert_eq!(remote.as_deref(), Some("one"));
}

#[tokio::test]
async fn a_remote_branch_is_told_from_its_remote_even_with_slashes_in_both() {
    let repo = TestRepository::empty().await;
    // New versions of git refuse to add a remote inside another, but a repository can have them from before.
    for key in ["remote.team.url", "remote.team/two.url"] {
        repo.run(&["config", key, "https://host/x.git"]).await;
    }

    let split = repo.git.split_remote(&repo.dir, "team/two/fix/login").await;

    assert_eq!(split, Ok(("team/two".to_string(), "fix/login".to_string())));
}
