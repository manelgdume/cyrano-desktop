use super::*;
use crate::request::GitTarget;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::{MockAnnounceChangesService, MockResolveRepoDirService};
use cyrano_domain::entities::{ProjectId, RepoStatus, SessionId};
use cyrano_domain::ports::{MockAbortOperation, MockContinueOperation, MockGetRepoStatus};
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
    resume: MockContinueOperation,
    abort: MockAbortOperation,
}

impl Mocks {
    /// `TARGET` is in `/code/app`, a repository where this stopped half way.
    fn in_repository(operation: Option<RepoOperation>) -> Self {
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
        mocks.expect_status(RepoStatus {
            operation,
            ..RepoStatus::default()
        });
        mocks
    }

    /// The next time it is read.
    fn expect_status(&mut self, status: RepoStatus) {
        self.get_status
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .return_const(Ok(status));
    }

    fn expect_announced(&mut self) {
        self.announce
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .return_const(());
    }

    async fn run(self, action: OperationAction) -> Result<RepoStatus, DomainError> {
        let use_case = ResolveOperationUseCase::new(ResolveOperationUseCaseDeps {
            dir: Arc::new(self.dir),
            announce: Arc::new(self.announce),
            get_status: Arc::new(self.get_status),
            resume: Arc::new(self.resume),
            abort: Arc::new(self.abort),
        });
        let target = TARGET;
        let response = use_case
            .execute(ResolveOperationUseCaseRequest { target, action })
            .await?;
        Ok(response.status)
    }
}

/// Once there is nothing in progress.
fn resolved() -> RepoStatus {
    RepoStatus {
        branch: Some("main".into()),
        ..RepoStatus::default()
    }
}

#[tokio::test]
async fn what_is_in_progress_is_finished() {
    let mut mocks = Mocks::in_repository(Some(RepoOperation::Rebase));
    mocks
        .resume
        .expect_execute()
        .withf(|input| (input.dir, input.operation) == ("/code/app", RepoOperation::Rebase))
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_announced();
    mocks.expect_status(resolved());

    let status = mocks.run(OperationAction::Continue).await;

    assert_eq!(status, Ok(resolved()));
}

#[tokio::test]
async fn what_is_in_progress_is_aborted() {
    let mut mocks = Mocks::in_repository(Some(RepoOperation::Merge));
    mocks
        .abort
        .expect_execute()
        .withf(|input| (input.dir, input.operation) == ("/code/app", RepoOperation::Merge))
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_announced();
    mocks.expect_status(resolved());

    let status = mocks.run(OperationAction::Abort).await;

    assert_eq!(status, Ok(resolved()));
}

#[tokio::test]
async fn with_nothing_in_progress_there_is_nothing_to_resolve() {
    for action in [OperationAction::Continue, OperationAction::Abort] {
        let error = Mocks::in_repository(None).run(action).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{action:?}");
        assert!(
            error.message.contains("there is no merge or rebase in progress"),
            "{error}"
        );
    }
}

/// Other files have changed by then.
#[tokio::test]
async fn stopping_at_the_next_conflict_is_an_error_and_is_announced() {
    let mut mocks = Mocks::in_repository(Some(RepoOperation::Rebase));
    mocks
        .resume
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("conflict in a.rs")));
    mocks.expect_announced();

    let error = mocks.run(OperationAction::Continue).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
