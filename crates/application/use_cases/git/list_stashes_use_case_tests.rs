use super::*;
use crate::request::GitTarget;
use crate::response::ResolveGitDirServiceResponse;
use crate::services::MockResolveGitDirService;
use cyrano_domain::entities::{ProjectId, SessionId, Stash};
use cyrano_domain::ports::{MockIsRepository, MockListStashes};
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

/// What `TARGET` has, in `/code/app`, which may not be a repository.
async fn run(is_repository: bool, list: MockListStashes) -> Vec<Stash> {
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
    let use_case = ListStashesUseCase::new(ListStashesUseCaseDeps {
        dir: Arc::new(dir),
        is_repository: Arc::new(repository),
        list_stashes: Arc::new(list),
    });
    let request = ListStashesUseCaseRequest { target: TARGET };
    use_case.execute(request).await.unwrap().stashes
}

fn stash() -> Stash {
    Stash {
        id: "abc1".into(),
        message: "half-done login".into(),
        time: OffsetDateTime::UNIX_EPOCH,
    }
}

#[tokio::test]
async fn they_are_the_ones_of_the_repository() {
    let mut list = MockListStashes::default();
    list.expect_execute()
        .with(eq("/code/app"))
        .times(1)
        .returning(|_| Ok(vec![stash()]));

    let stashes = run(true, list).await;

    assert_eq!(stashes, [stash()]);
}

#[tokio::test]
async fn outside_a_repository_there_are_none() {
    let stashes = run(false, MockListStashes::default()).await;

    assert_eq!(stashes, []);
}
