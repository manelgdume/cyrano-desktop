use super::*;
use crate::request::GitTarget;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::{MockAnnounceChangesService, MockResolveRepoDirService};
use cyrano_domain::entities::{FileChange, ProjectId, RepoStatus, SessionId};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{MockDiscardFiles, MockGetRepoStatus, MockStageFiles, MockUnstageFiles};
use cyrano_domain::value_objects::ChangeKind;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

#[derive(Default)]
struct Mocks {
    dir: MockResolveRepoDirService,
    announce: MockAnnounceChangesService,
    get_status: MockGetRepoStatus,
    stage: MockStageFiles,
    unstage: MockUnstageFiles,
    discard: MockDiscardFiles,
}

impl Mocks {
    /// `TARGET` is a repository in `/code/app`.
    fn in_repository() -> Self {
        let mut mocks = Self::default();
        mocks
            .dir
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .returning(|_| {
                Ok(ResolveRepoDirServiceResponse {
                    dir: "/code/app".into(),
                })
            });
        mocks
    }

    /// With `new` unstaged, `ready` staged and `both` in both states.
    fn with_changes() -> Self {
        let mut mocks = Self::in_repository();
        mocks
            .get_status
            .expect_execute()
            .with(eq("/code/app"))
            .returning(|_| Ok(changed()));
        mocks
    }

    /// Git takes these files, all at once.
    fn expect_run(&mut self, action: StageAction, paths: &'static [&'static str]) {
        let expected = move |files: &GitPaths<'_>| files.dir == "/code/app" && files.paths == paths;
        match action {
            StageAction::Stage => {
                let stage = self.stage.expect_execute();
                stage.withf(expected).times(1).returning(|_| Ok(()));
            }
            StageAction::Unstage => {
                let unstage = self.unstage.expect_execute();
                unstage.withf(expected).times(1).returning(|_| Ok(()));
            }
            StageAction::Discard => {
                let discard = self.discard.expect_execute();
                discard.withf(expected).times(1).returning(|_| Ok(()));
            }
        }
    }

    fn expect_announced(&mut self) {
        self.announce
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .return_const(());
    }

    async fn run(self, action: StageAction, paths: &[&str]) -> Result<RepoStatus, DomainError> {
        let use_case = ChangeFilesUseCase::new(ChangeFilesUseCaseDeps {
            dir: Arc::new(self.dir),
            announce: Arc::new(self.announce),
            get_status: Arc::new(self.get_status),
            stage: Arc::new(self.stage),
            unstage: Arc::new(self.unstage),
            discard: Arc::new(self.discard),
        });
        let request = ChangeFilesUseCaseRequest {
            target: TARGET,
            action,
            paths: paths.iter().map(ToString::to_string).collect(),
        };
        Ok(use_case.execute(request).await?.status)
    }
}

fn change(path: &str, staged: bool) -> FileChange {
    FileChange {
        path: path.into(),
        kind: ChangeKind::Modified,
        staged,
        added: 1,
        removed: 0,
    }
}

fn changed() -> RepoStatus {
    RepoStatus {
        changes: vec![
            change("both", true),
            change("both", false),
            change("new", false),
            change("ready", true),
        ],
        ..RepoStatus::default()
    }
}

#[tokio::test]
async fn only_the_chosen_files_change_and_it_is_announced() {
    for action in [StageAction::Stage, StageAction::Unstage, StageAction::Discard] {
        let mut mocks = Mocks::with_changes();
        mocks.expect_run(action, &["new"]);
        mocks.expect_announced();

        let status = mocks.run(action, &["new"]).await;

        assert_eq!(status, Ok(changed()), "{action:?}");
    }
}

/// Discarding a staged file would lose what the user set apart to commit.
#[tokio::test]
async fn without_files_it_takes_every_one_the_action_applies_to() {
    for (action, expected) in [
        (StageAction::Stage, &["both", "new"]),
        (StageAction::Unstage, &["both", "ready"]),
        (StageAction::Discard, &["both", "new"]),
    ] {
        let mut mocks = Mocks::with_changes();
        mocks.expect_run(action, expected);
        mocks.expect_announced();

        let status = mocks.run(action, &[]).await;

        assert_eq!(status, Ok(changed()), "{action:?}");
    }
}

/// Git takes no paths as "everything" or as an error, depending on the command.
#[tokio::test]
async fn with_nothing_changed_git_is_not_run() {
    let mut mocks = Mocks::in_repository();
    mocks
        .get_status
        .expect_execute()
        .returning(|_| Ok(RepoStatus::default()));
    mocks.announce.expect_execute().return_const(());

    let status = mocks.run(StageAction::Discard, &[]).await;

    assert_eq!(status, Ok(RepoStatus::default()));
}

#[tokio::test]
async fn one_file_outside_the_repository_refuses_them_all() {
    for path in ["../secrets", "/etc/passwd", "src/../../x"] {
        let mocks = Mocks::in_repository();

        let error = mocks
            .run(StageAction::Discard, &["new", path])
            .await
            .expect_err(path);

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{path}");
        assert!(error.message.contains("is outside the workspace"), "{error}");
    }
}

/// Git may have changed some of the files before it stopped.
#[tokio::test]
async fn a_change_that_fails_is_announced_too() {
    let mut mocks = Mocks::in_repository();
    mocks.expect_announced();
    mocks
        .stage
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("index.lock exists")));

    let error = mocks.run(StageAction::Stage, &["new"]).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
