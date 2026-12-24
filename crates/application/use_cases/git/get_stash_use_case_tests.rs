use super::*;
use crate::request::GitTarget;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::MockResolveRepoDirService;
use cyrano_domain::entities::{FilePatch, ProjectId, SessionId};
use cyrano_domain::ports::MockGetStashPatch;
use cyrano_shared::errors::ErrorKind;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};
const PATCH: &str =
    "diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1 +1,2 @@\n a\n+b\n";

async fn run(
    dir: MockResolveRepoDirService,
    get_patch: MockGetStashPatch,
    id: &str,
) -> Result<Vec<FilePatch>, DomainError> {
    let use_case = GetStashUseCase::new(GetStashUseCaseDeps {
        dir: Arc::new(dir),
        get_patch: Arc::new(get_patch),
    });
    let request = GetStashUseCaseRequest {
        target: TARGET,
        id: id.into(),
    };
    Ok(use_case.execute(request).await?.files)
}

#[tokio::test]
async fn a_stash_is_read_file_by_file() {
    let mut dir = MockResolveRepoDirService::default();
    dir.expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(ResolveRepoDirServiceResponse {
                dir: "/code/app".into(),
            })
        });
    let mut get_patch = MockGetStashPatch::default();
    get_patch
        .expect_execute()
        .withf(|input| (input.dir, input.id) == ("/code/app", "0a1B"))
        .times(1)
        .returning(|_| Ok(PATCH.into()));

    let files = run(dir, get_patch, "0a1B").await.unwrap();

    let seen: Vec<_> = files
        .iter()
        .map(|file| (file.path.as_str(), file.diff.added))
        .collect();
    assert_eq!(seen, [("src/a.rs", 1)]);
}

#[tokio::test]
async fn what_is_not_the_id_of_a_commit_never_reaches_git() {
    for id in ["", "--all", "stash@{0}", "abc1 "] {
        let (dir, get_patch) = (MockResolveRepoDirService::default(), MockGetStashPatch::default());

        let error = run(dir, get_patch, id).await.expect_err(id);

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{id:?}");
        assert!(error.message.contains("it is not the id of a stash"), "{error}");
    }
}
