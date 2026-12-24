use super::*;
use crate::clients::git::TestRepository;

#[tokio::test]
async fn it_has_what_changed_the_repository_and_not_what_only_read_it() {
    let repo = TestRepository::empty().await;
    let git = repo.git.clone();
    let output = GitOutputAdapter::new(GitOutputAdapterDeps { git });

    repo.stage("a.txt", "one\n").await;
    repo.status().await;

    let records = ListGitOutput::execute(&output).await.unwrap();
    let commands: Vec<_> = records.iter().map(|record| record.command.as_str()).collect();
    assert_eq!(commands, ["git init -q -b main", "git add a.txt"]);
}
