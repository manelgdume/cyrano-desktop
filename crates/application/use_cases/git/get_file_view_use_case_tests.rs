use super::*;
use crate::request::GitTarget;
use crate::response::ResolveGitDirServiceResponse;
use crate::services::MockResolveGitDirService;
use cyrano_domain::entities::{ProjectId, SessionId};
use cyrano_domain::exceptions::WorkspaceError;
use cyrano_domain::ports::{MockGetFileVersions, MockIsRepository, MockReadFile};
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
    get_file_versions: MockGetFileVersions,
    read_file: MockReadFile,
}

impl Mocks {
    /// `TARGET` is in `/code/app`.
    fn in_folder() -> Self {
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
    }

    /// In a repository with these versions of `src/a.rs`, or in a plain folder.
    fn with_versions(versions: Option<FileVersions>) -> Self {
        let mut mocks = Self::in_folder();
        let is_repository = versions.is_some();
        mocks
            .is_repository
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .returning(move |_| Ok(is_repository));
        if let Some(versions) = versions {
            mocks
                .get_file_versions
                .expect_execute()
                .withf(|input| (input.dir, input.path) == ("/code/app", "src/a.rs"))
                .times(1)
                .return_const(Ok(versions));
        }
        mocks
    }

    async fn run(self, path: &str) -> Result<GetFileViewUseCaseResponse, DomainError> {
        let use_case = GetFileViewUseCase::new(GetFileViewUseCaseDeps {
            dir: Arc::new(self.dir),
            is_repository: Arc::new(self.is_repository),
            get_file_versions: Arc::new(self.get_file_versions),
            read_file: Arc::new(self.read_file),
        });
        let request = GetFileViewUseCaseRequest {
            target: TARGET,
            path: path.into(),
        };
        use_case.execute(request).await
    }
}

fn versions(head: Option<&str>, index: Option<&str>, worktree: Option<&str>) -> FileVersions {
    FileVersions {
        head: head.map(String::from),
        index: index.map(String::from),
        worktree: worktree.map(String::from),
        binary: false,
    }
}

/// Lines added and removed.
fn count(diff: &FileDiff) -> (u32, u32) {
    (diff.added, diff.removed)
}

#[tokio::test]
async fn staged_and_unstaged_lines_are_told_apart() {
    let (head, both) = (Some("a\n"), Some("a\nb\n"));
    for (case, versions, staged, unstaged) in [
        ("both", versions(head, both, Some("b\n")), (1, 0), (0, 1)),
        ("only staged", versions(head, both, both), (1, 0), (0, 0)),
        ("untracked", versions(None, None, both), (0, 0), (2, 0)),
        ("deleted", versions(head, head, None), (0, 0), (0, 1)),
        ("deleted and staged", versions(head, None, None), (0, 1), (0, 0)),
        (
            "deleted only from the index",
            versions(head, None, head),
            (0, 1),
            (1, 0),
        ),
        (
            "in conflict",
            versions(head, head, Some("<<<\na\n>>>\n")),
            (0, 0),
            (2, 0),
        ),
    ] {
        let mocks = Mocks::with_versions(Some(versions.clone()));

        let view = mocks.run("src/a.rs").await.expect(case);

        assert_eq!(count(&view.staged), staged, "{case}");
        assert_eq!(count(&view.unstaged), unstaged, "{case}");
        assert_eq!(view.versions, versions, "{case}");
    }
}

#[tokio::test]
async fn git_is_asked_for_the_path_inside_the_repository() {
    let mocks = Mocks::with_versions(Some(FileVersions::default()));

    let view = mocks.run("/code/app/src/./a.rs").await.unwrap();

    assert_eq!(view.path, "src/a.rs");
}

#[tokio::test]
async fn outside_a_repository_there_is_only_the_file_on_disk_if_it_can_be_read() {
    for text in [Some("a\n"), None] {
        let mut mocks = Mocks::with_versions(None);
        mocks
            .read_file
            .expect_execute()
            .withf(|file| (file.root, file.path) == ("/code/app", "/code/app/src/a.rs"))
            .times(1)
            .returning(move |_| text.map(String::from).ok_or(WorkspaceError::io("not text")));

        let view = mocks.run("src/a.rs").await.unwrap();

        assert_eq!(view.versions, versions(None, None, text));
    }
}

#[tokio::test]
async fn a_file_outside_the_project_is_never_read() {
    for path in ["../secrets", "/etc/passwd"] {
        let error = Mocks::in_folder().run(path).await.err().expect(path);

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{path}");
        assert!(error.message.contains("is outside the workspace"), "{error}");
    }
}
