use super::*;
use crate::request::GitTarget;
use crate::response::ResolveGitDirServiceResponse;
use crate::services::MockResolveGitDirService;
use cyrano_domain::entities::{Commit, ProjectId, SessionId};
use cyrano_domain::ports::{MockGetCommitLog, MockIsRepository};
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

/// The commits of `TARGET`, in `/code/app`, which may not be a repository.
async fn run(is_repository: bool, get_log: MockGetCommitLog, limit: usize) -> Vec<Commit> {
    let mut dir = MockResolveGitDirService::default();
    dir.expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(ResolveGitDirServiceResponse {
                dir: "/code/app".into(),
            })
        });
    let mut repository = MockIsRepository::default();
    repository
        .expect_execute()
        .with(eq("/code/app"))
        .times(1)
        .returning(move |_| Ok(is_repository));
    let use_case = GetGraphUseCase::new(GetGraphUseCaseDeps {
        dir: Arc::new(dir),
        is_repository: Arc::new(repository),
        get_log: Arc::new(get_log),
    });
    let target = TARGET;
    let response = use_case.execute(GetGraphUseCaseRequest { target, limit }).await;
    response.unwrap().commits
}

fn commit() -> Commit {
    Commit {
        id: "0a1b2c3d4e".into(),
        summary: "Fix login".into(),
        author: "Ada".into(),
        time: OffsetDateTime::UNIX_EPOCH,
        parents: Vec::new(),
        refs: Vec::new(),
    }
}

#[tokio::test]
async fn it_reads_from_one_to_five_hundred_commits() {
    for (asked, expected) in [(0, 1), (1, 1), (120, 120), (500, 500), (9000, 500)] {
        let mut get_log = MockGetCommitLog::default();
        get_log
            .expect_execute()
            .withf(move |input| (input.dir, input.limit) == ("/code/app", expected))
            .times(1)
            .returning(|_| Ok(vec![commit()]));

        let commits = run(true, get_log, asked).await;

        assert_eq!(commits, [commit()], "{asked}");
    }
}

#[tokio::test]
async fn outside_a_repository_there_are_no_commits() {
    let commits = run(false, MockGetCommitLog::default(), 50).await;

    assert_eq!(commits, []);
}
