use super::*;
use crate::request::GitTarget;
use crate::response::ResolveGitDirServiceResponse;
use crate::services::MockResolveGitDirService;
use cyrano_domain::entities::{ProjectId, Remote, SessionId};
use cyrano_domain::ports::{MockIsRepository, MockListRemotes};
use mockall::predicate::eq;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

/// What `TARGET` has, in `/code/app`, which may not be a repository.
async fn run(is_repository: bool, list: MockListRemotes) -> Vec<Remote> {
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
    let use_case = ListRemotesUseCase::new(ListRemotesUseCaseDeps {
        dir: Arc::new(dir),
        is_repository: Arc::new(repository),
        list: Arc::new(list),
    });
    let request = ListRemotesUseCaseRequest { target: TARGET };
    use_case.execute(request).await.unwrap().remotes
}

fn origin() -> Remote {
    Remote {
        name: "origin".into(),
        url: "https://host/app".into(),
    }
}

#[tokio::test]
async fn they_are_the_ones_of_the_repository() {
    let mut list = MockListRemotes::default();
    list.expect_execute()
        .with(eq("/code/app"))
        .times(1)
        .returning(|_| Ok(vec![origin()]));

    let remotes = run(true, list).await;

    assert_eq!(remotes, [origin()]);
}

#[tokio::test]
async fn outside_a_repository_there_are_none() {
    let remotes = run(false, MockListRemotes::default()).await;

    assert_eq!(remotes, []);
}
