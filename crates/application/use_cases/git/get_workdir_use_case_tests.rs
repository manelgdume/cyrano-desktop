use super::*;
use crate::request::GitTarget;
use crate::response::ResolveGitDirServiceResponse;
use crate::services::MockResolveGitDirService;
use cyrano_domain::entities::{ProjectId, SessionId};
use cyrano_shared::errors::ErrorKind;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

async fn run(dir: MockResolveGitDirService) -> Result<String, DomainError> {
    let use_case = GetWorkdirUseCase::new(GetWorkdirUseCaseDeps { dir: Arc::new(dir) });
    let request = GetWorkdirUseCaseRequest { target: TARGET };
    Ok(use_case.execute(request).await?.dir)
}

#[tokio::test]
async fn it_is_the_folder_git_works_in() {
    let mut dir = MockResolveGitDirService::default();
    dir.expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(ResolveGitDirServiceResponse {
                dir: "/wt/agent".into(),
            })
        });

    let workdir = run(dir).await;

    assert_eq!(workdir.as_deref(), Ok("/wt/agent"));
}

#[tokio::test]
async fn a_target_that_does_not_exist_has_none() {
    let mut dir = MockResolveGitDirService::default();
    dir.expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "session not found")));

    let error = run(dir).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}
