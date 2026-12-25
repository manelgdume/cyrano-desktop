use super::*;
use crate::request::GitTarget;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::MockResolveRepoDirService;
use cyrano_domain::entities::{ProjectId, SessionId};
use cyrano_domain::ports::MockListBranchFiles;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

#[tokio::test]
async fn every_file_of_the_branch_is_listed_in_order() {
    let mut dir = MockResolveRepoDirService::default();
    dir.expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(ResolveRepoDirServiceResponse {
                dir: "/code/app".into(),
            })
        });
    let mut list_branch_files = MockListBranchFiles::default();
    list_branch_files
        .expect_execute()
        .withf(|input| (input.dir, input.branch) == ("/code/app", "develop"))
        .times(1)
        .returning(|_| Ok(["src-b.rs", "src/a.rs", "a.txt"].map(String::from).to_vec()));
    let use_case = ListBranchFilesUseCase::new(ListBranchFilesUseCaseDeps {
        dir: Arc::new(dir),
        list_branch_files: Arc::new(list_branch_files),
    });

    let request = ListBranchFilesUseCaseRequest {
        target: TARGET,
        branch: "develop".into(),
    };
    let response = use_case.execute(request).await;

    assert_eq!(response.unwrap().files, ["a.txt", "src-b.rs", "src/a.rs"]);
}
