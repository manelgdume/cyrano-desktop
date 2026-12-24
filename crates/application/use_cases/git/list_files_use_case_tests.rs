use super::*;
use crate::request::GitTarget;
use crate::response::ResolveGitDirServiceResponse;
use crate::services::MockResolveGitDirService;
use cyrano_domain::entities::{ProjectId, SessionId};
use cyrano_domain::ports::MockGlobFiles;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

/// The disk gives them in any order.
#[tokio::test]
async fn every_file_is_listed_in_order() {
    let mut dir = MockResolveGitDirService::default();
    dir.expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(ResolveGitDirServiceResponse {
                dir: "/code/app".into(),
            })
        });
    let mut glob = MockGlobFiles::default();
    glob.expect_execute()
        .withf(|input| (input.root, input.pattern, input.limit) == ("/code/app", "**/*", 5000))
        .times(1)
        .returning(|_| Ok(["src/b.rs", "a.txt", "src/a.rs"].map(String::from).to_vec()));
    let use_case = ListFilesUseCase::new(ListFilesUseCaseDeps {
        dir: Arc::new(dir),
        glob: Arc::new(glob),
    });

    let response = use_case.execute(ListFilesUseCaseRequest { target: TARGET }).await;

    assert_eq!(response.unwrap().files, ["a.txt", "src/a.rs", "src/b.rs"]);
}
