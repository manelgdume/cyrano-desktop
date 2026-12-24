use super::*;
use crate::request::GitTarget;
use crate::response::ResolveGitDirServiceResponse;
use crate::services::{MockAnnounceChangesService, MockResolveGitDirService};
use cyrano_domain::entities::{ProjectId, SessionId};
use cyrano_domain::exceptions::WorkspaceError;
use cyrano_domain::ports::MockWriteFile;
use cyrano_shared::errors::ErrorKind;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

/// Saves "text" in a file of `TARGET`, which is in `/code/app`.
async fn run(
    write_file: MockWriteFile,
    announce: MockAnnounceChangesService,
    path: &str,
) -> Result<(), DomainError> {
    let mut dir = MockResolveGitDirService::default();
    dir.expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(ResolveGitDirServiceResponse {
                dir: "/code/app".into(),
            })
        });
    let use_case = SaveFileUseCase::new(SaveFileUseCaseDeps {
        dir: Arc::new(dir),
        announce: Arc::new(announce),
        write_file: Arc::new(write_file),
    });
    let request = SaveFileUseCaseRequest {
        target: TARGET,
        path: path.into(),
        content: "text".into(),
    };
    use_case.execute(request).await
}

#[tokio::test]
async fn a_file_is_written_in_the_project_and_announced() {
    let mut write_file = MockWriteFile::default();
    write_file
        .expect_execute()
        .withf(|input| (input.root, input.path, input.content) == ("/code/app", "/code/app/src/a.rs", "text"))
        .times(1)
        .returning(|_| Ok(()));
    let mut announce = MockAnnounceChangesService::default();
    announce
        .expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .return_const(());

    let result = run(write_file, announce, "src/./a.rs").await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn a_file_outside_the_project_is_never_written() {
    for path in ["../secrets", "/etc/passwd"] {
        let (write_file, announce) = (MockWriteFile::default(), MockAnnounceChangesService::default());

        let error = run(write_file, announce, path).await.expect_err(path);

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{path}");
        assert!(error.message.contains("is outside the workspace"), "{error}");
    }
}

#[tokio::test]
async fn a_file_that_could_not_be_written_is_not_announced() {
    let mut write_file = MockWriteFile::default();
    write_file
        .expect_execute()
        .times(1)
        .returning(|_| Err(WorkspaceError::io("read-only file")));

    let error = run(write_file, MockAnnounceChangesService::default(), "a.rs")
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
