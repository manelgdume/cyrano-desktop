use super::*;
use crate::request::GitTarget;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::{MockAnnounceChangesService, MockResolveRepoDirService};
use cyrano_domain::entities::{FileChange, ProjectId, SessionId};
use cyrano_domain::ports::{
    MockAmendCommit, MockCreateCommit, MockGetRepoStatus, MockPushBranch, MockStageFiles,
};
use cyrano_domain::value_objects::ChangeKind;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use time::OffsetDateTime;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};
const STAGED: (&str, bool) = ("a", true);
const UNSTAGED: (&str, bool) = ("b", false);

#[derive(Default)]
struct Mocks {
    dir: MockResolveRepoDirService,
    announce: MockAnnounceChangesService,
    get_status: MockGetRepoStatus,
    stage: MockStageFiles,
    commit: MockCreateCommit,
    amend: MockAmendCommit,
    push: MockPushBranch,
    order: Sequence,
}

impl Mocks {
    /// `TARGET` is in `/code/app`, with these changed files (and whether each is staged).
    fn with_changes(changes: &[(&str, bool)]) -> Self {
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
            .get_status
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .return_const(Ok(status(changes)));
        mocks
    }

    /// `b` is staged, before anything else.
    fn expect_staged(&mut self) {
        self.stage
            .expect_execute()
            .withf(|files| files.dir == "/code/app" && files.paths == ["b"])
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|_| Ok(()));
    }

    fn expect_commit(&mut self, message: &'static str, signoff: bool) {
        self.commit
            .expect_execute()
            .withf(move |input| (input.dir, input.message, input.signoff) == ("/code/app", message, signoff))
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|_| Ok(made()));
    }

    fn expect_amend(&mut self, message: Option<&'static str>) {
        self.amend
            .expect_execute()
            .withf(move |input| (input.dir, input.message) == ("/code/app", message))
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|_| Ok(made()));
    }

    fn expect_announced(&mut self) {
        self.announce
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .return_const(());
    }

    /// The commit, and why it could not be pushed.
    async fn run(
        self,
        request: CommitChangesUseCaseRequest,
    ) -> Result<(Commit, Option<String>), DomainError> {
        let use_case = CommitChangesUseCase::new(CommitChangesUseCaseDeps {
            dir: Arc::new(self.dir),
            announce: Arc::new(self.announce),
            get_status: Arc::new(self.get_status),
            stage: Arc::new(self.stage),
            commit: Arc::new(self.commit),
            amend: Arc::new(self.amend),
            push: Arc::new(self.push),
        });
        let response = use_case.execute(request).await?;
        Ok((response.commit, response.push_error))
    }
}

fn status(changes: &[(&str, bool)]) -> RepoStatus {
    RepoStatus {
        changes: changes
            .iter()
            .map(|&(path, staged)| FileChange {
                path: path.into(),
                kind: ChangeKind::Modified,
                staged,
                added: 1,
                removed: 0,
            })
            .collect(),
        ..RepoStatus::default()
    }
}

/// The commit git answers with.
fn made() -> Commit {
    Commit {
        id: "0a1b2c3d4e".into(),
        summary: "Fix login".into(),
        author: "Ada".into(),
        time: OffsetDateTime::UNIX_EPOCH,
        parents: Vec::new(),
        refs: Vec::new(),
    }
}

fn commit(message: &str, all: bool) -> CommitChangesUseCaseRequest {
    CommitChangesUseCaseRequest {
        target: TARGET,
        message: message.into(),
        all,
        amend: false,
        signoff: false,
        push: false,
    }
}

fn amend(message: &str, all: bool) -> CommitChangesUseCaseRequest {
    CommitChangesUseCaseRequest {
        amend: true,
        ..commit(message, all)
    }
}

#[tokio::test]
async fn commits_what_is_staged_unless_there_is_nothing_or_all_is_asked_for() {
    for (changes, all, stages) in [
        (&[STAGED, UNSTAGED][..], false, false),
        (&[STAGED, UNSTAGED], true, true),
        (&[STAGED], true, false),
        (&[UNSTAGED], false, true),
    ] {
        let mut mocks = Mocks::with_changes(changes);
        if stages {
            mocks.expect_staged();
        }
        mocks.expect_commit("Fix login", false);
        mocks.expect_announced();

        let result = mocks.run(commit(" Fix login\n", all)).await;

        assert_eq!(result, Ok((made(), None)), "{changes:?}, all: {all}");
    }
}

#[tokio::test]
async fn a_commit_is_signed_off_when_asked() {
    let mut mocks = Mocks::with_changes(&[STAGED]);
    mocks.expect_commit("Fix login", true);
    mocks.expect_announced();
    let request = CommitChangesUseCaseRequest {
        signoff: true,
        ..commit("Fix login", false)
    };

    let result = mocks.run(request).await;

    assert_eq!(result, Ok((made(), None)));
}

#[tokio::test]
async fn a_commit_needs_changes_and_a_message() {
    for (changes, message, reason) in [
        (&[][..], "x", "there is nothing to commit"),
        (&[STAGED], " ", "commit.message: must not be empty"),
    ] {
        let error = Mocks::with_changes(changes)
            .run(commit(message, false))
            .await
            .unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{reason}");
        assert!(error.message.contains(reason), "{error}");
    }
}

#[tokio::test]
async fn amending_never_adds_unstaged_changes_on_its_own() {
    for (change, message, all, stages, expected) in [
        (UNSTAGED, " new ", false, false, Some("new")),
        (UNSTAGED, "", true, true, None),
        (STAGED, "", false, false, None),
        (STAGED, "", true, false, None),
    ] {
        let mut mocks = Mocks::with_changes(&[change]);
        if stages {
            mocks.expect_staged();
        }
        mocks.expect_amend(expected);
        mocks.expect_announced();

        let result = mocks.run(amend(message, all)).await;

        assert_eq!(
            result,
            Ok((made(), None)),
            "{change:?}, message {message:?}, all: {all}"
        );
    }
}

#[tokio::test]
async fn amending_needs_something_to_add_or_a_new_message() {
    for (changes, all) in [(&[UNSTAGED][..], false), (&[], true)] {
        let error = Mocks::with_changes(changes)
            .run(amend(" ", all))
            .await
            .unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{changes:?}");
        assert!(error.message.contains("stage the changes to add"), "{error}");
    }
}

/// The commit is made either way, so it is never reported as failed.
#[tokio::test]
async fn a_push_that_fails_is_reported_with_the_commit() {
    for (pushed, push_error) in [
        (Ok(()), None),
        (
            Err(GitError::command_failed("no remote")),
            Some("git failed: no remote".to_string()),
        ),
    ] {
        let mut mocks = Mocks::with_changes(&[STAGED]);
        mocks.expect_commit("Fix login", false);
        mocks
            .push
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .in_sequence(&mut mocks.order)
            .return_const(pushed);
        mocks.expect_announced();
        let request = CommitChangesUseCaseRequest {
            push: true,
            ..commit("Fix login", false)
        };

        let result = mocks.run(request).await;

        assert_eq!(result, Ok((made(), push_error)));
    }
}

#[tokio::test]
async fn a_commit_that_fails_is_neither_pushed_nor_announced() {
    let mut mocks = Mocks::with_changes(&[STAGED]);
    mocks
        .commit
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("the hook refused it")));
    let request = CommitChangesUseCaseRequest {
        push: true,
        ..commit("Fix login", false)
    };

    let error = mocks.run(request).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
