use super::*;
use crate::request::GitTarget;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::{MockAnnounceChangesService, MockResolveRepoDirService};
use cyrano_domain::entities::{ProjectId, RepoStatus, SessionId};
use cyrano_domain::exceptions::{GitError, GitResult};
use cyrano_domain::ports::{MockGetRepoStatus, MockUndoCommit};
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
    undo: MockUndoCommit,
}

impl Mocks {
    /// `TARGET` is in `/code/app`, where undoing the last commit gives this.
    fn with_undo(undone: GitResult<String>) -> Self {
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
            .undo
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .return_const(undone);
        mocks
    }

    /// It is announced, and the status read after it.
    fn expect_changed(&mut self, status: GitResult<RepoStatus>) {
        self.announce
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .return_const(());
        self.get_status
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .return_const(status);
    }

    /// The message of the commit taken back, and the status after it.
    async fn run(self) -> Result<(String, RepoStatus), DomainError> {
        let use_case = UndoCommitUseCase::new(UndoCommitUseCaseDeps {
            dir: Arc::new(self.dir),
            announce: Arc::new(self.announce),
            get_status: Arc::new(self.get_status),
            undo: Arc::new(self.undo),
        });
        let request = UndoCommitUseCaseRequest { target: TARGET };
        let response = use_case.execute(request).await?;
        Ok((response.message, response.status))
    }
}

#[tokio::test]
async fn the_message_comes_back_to_be_edited() {
    let status = RepoStatus {
        ahead: 1,
        ..RepoStatus::default()
    };
    let mut mocks = Mocks::with_undo(Ok("Fix login".into()));
    mocks.expect_changed(Ok(status.clone()));

    let result = mocks.run().await;

    assert_eq!(result, Ok(("Fix login".into(), status)));
}

#[tokio::test]
async fn a_commit_that_can_not_be_undone_is_not_announced() {
    let mocks = Mocks::with_undo(Err(GitError::command_failed("there is no commit")));

    let error = mocks.run().await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

/// Once the commit is undone the UI has to know, whatever fails later.
#[tokio::test]
async fn it_is_announced_even_if_the_status_can_not_be_read() {
    let mut mocks = Mocks::with_undo(Ok("Fix login".into()));
    mocks.expect_changed(Err(GitError::command_failed("it stopped")));

    let error = mocks.run().await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
