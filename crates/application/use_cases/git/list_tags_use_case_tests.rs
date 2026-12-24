use super::*;
use crate::request::GitTarget;
use crate::response::ResolveGitDirServiceResponse;
use crate::services::MockResolveGitDirService;
use cyrano_domain::entities::{ProjectId, SessionId};
use cyrano_domain::ports::{MockIsRepository, MockListRemoteTags, MockListTags};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

#[derive(Default)]
struct Mocks {
    dir: MockResolveGitDirService,
    is_repository: MockIsRepository,
    list: MockListTags,
    list_remote: MockListRemoteTags,
}

impl Mocks {
    /// `TARGET` is in `/code/app`, which may not be a repository.
    fn in_folder(is_repository: bool) -> Self {
        let mut mocks = Self::default();
        mocks
            .dir
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .returning(|_| {
                Ok(ResolveGitDirServiceResponse {
                    dir: "/code/app".into(),
                })
            });
        mocks
            .is_repository
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .returning(move |_| Ok(is_repository));
        mocks
    }

    async fn run(self, remote: Option<&str>) -> Result<Vec<Tag>, DomainError> {
        let use_case = ListTagsUseCase::new(ListTagsUseCaseDeps {
            dir: Arc::new(self.dir),
            is_repository: Arc::new(self.is_repository),
            list: Arc::new(self.list),
            list_remote: Arc::new(self.list_remote),
        });
        let request = ListTagsUseCaseRequest {
            target: TARGET,
            remote: remote.map(String::from),
        };
        Ok(use_case.execute(request).await?.tags)
    }
}

fn tag(name: &str, summary: &str) -> Tag {
    Tag {
        name: name.into(),
        summary: summary.into(),
    }
}

#[tokio::test]
async fn they_are_the_ones_of_the_repository() {
    let mut mocks = Mocks::in_folder(true);
    mocks
        .list
        .expect_execute()
        .with(eq("/code/app"))
        .times(1)
        .returning(|_| Ok(vec![tag("v1", "First release")]));

    let tags = mocks.run(None).await;

    assert_eq!(tags, Ok(vec![tag("v1", "First release")]));
}

#[tokio::test]
async fn the_ones_of_a_remote_have_only_a_name() {
    let mut mocks = Mocks::in_folder(true);
    mocks
        .list_remote
        .expect_execute()
        .withf(|input| (input.dir, input.remote) == ("/code/app", "origin"))
        .times(1)
        .returning(|_| Ok(vec!["v2".into()]));

    let tags = mocks.run(Some(" origin ")).await;

    assert_eq!(tags, Ok(vec![tag("v2", "")]));
}

#[tokio::test]
async fn outside_a_repository_there_are_none() {
    for remote in [None, Some("origin")] {
        let tags = Mocks::in_folder(false).run(remote).await;

        assert_eq!(tags, Ok(Vec::new()), "{remote:?}");
    }
}

#[tokio::test]
async fn a_remote_git_could_read_as_an_option_is_refused() {
    let mocks = Mocks::in_folder(true);

    let error = mocks.run(Some("--upload-pack=x")).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("remote: \"--upload-pack=x\""), "{error}");
}
