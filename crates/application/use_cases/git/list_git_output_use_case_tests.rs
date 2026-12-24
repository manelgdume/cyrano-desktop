use super::*;
use cyrano_domain::entities::GitRecord;
use cyrano_domain::ports::MockListGitOutput;
use time::OffsetDateTime;

fn record() -> GitRecord {
    GitRecord {
        time: OffsetDateTime::UNIX_EPOCH,
        dir: "/code/app".into(),
        command: "git push".into(),
        ok: false,
        duration_ms: 12,
        output: "no remote".into(),
    }
}

#[tokio::test]
async fn it_gives_what_git_ran() {
    let mut list = MockListGitOutput::default();
    list.expect_execute().times(1).returning(|| Ok(vec![record()]));
    let use_case = ListGitOutputUseCase::new(ListGitOutputUseCaseDeps { list: Arc::new(list) });

    let response = use_case.execute().await;

    assert_eq!(response.unwrap().records, [record()]);
}
