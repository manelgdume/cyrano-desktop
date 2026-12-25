use super::*;
use crate::request::GitTarget;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::MockResolveRepoDirService;
use cyrano_domain::entities::{BranchFile, ProjectId, SessionId};
use cyrano_domain::ports::MockGetBranchFile;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

#[tokio::test]
async fn the_file_is_the_one_the_branch_has() {
    let mut dir = MockResolveRepoDirService::default();
    dir.expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(ResolveRepoDirServiceResponse {
                dir: "/code/app".into(),
            })
        });
    let file = BranchFile {
        text: Some("theirs".into()),
        binary: false,
    };
    let mut get_branch_file = MockGetBranchFile::default();
    get_branch_file
        .expect_execute()
        .withf(|input| (input.dir, input.branch, input.path) == ("/code/app", "develop", "src/a.rs"))
        .times(1)
        .return_const(Ok(file.clone()));
    let use_case = GetBranchFileUseCase::new(GetBranchFileUseCaseDeps {
        dir: Arc::new(dir),
        get_branch_file: Arc::new(get_branch_file),
    });

    let request = GetBranchFileUseCaseRequest {
        target: TARGET,
        branch: "develop".into(),
        path: "src/a.rs".into(),
    };
    let response = use_case.execute(request).await;

    assert_eq!(response.unwrap().file, file);
}
