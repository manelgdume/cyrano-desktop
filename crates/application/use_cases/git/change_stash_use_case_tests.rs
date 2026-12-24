use super::*;
use crate::request::GitTarget;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::{MockAnnounceChangesService, MockResolveRepoDirService};
use cyrano_domain::entities::{FileChange, ProjectId, RepoStatus, SessionId, Stash};
use cyrano_domain::ports::{
    MockApplyStash, MockClearStashes, MockDropStash, MockGetRepoStatus, MockListStashes, MockPopStash,
    MockSaveStash,
};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};
const EDITED: (ChangeKind, bool) = (ChangeKind::Modified, false);
const STAGED: (ChangeKind, bool) = (ChangeKind::Modified, true);
const UNTRACKED: (ChangeKind, bool) = (ChangeKind::Untracked, false);

#[derive(Default)]
struct Mocks {
    dir: MockResolveRepoDirService,
    announce: MockAnnounceChangesService,
    get_status: MockGetRepoStatus,
    list_stashes: MockListStashes,
    save: MockSaveStash,
    apply: MockApplyStash,
    pop: MockPopStash,
    drop: MockDropStash,
    clear: MockClearStashes,
}

impl Mocks {
    /// `TARGET` is in `/code/app`, with changes of these kinds (and whether each is staged).
    fn with_changes(changes: &[(ChangeKind, bool)]) -> Self {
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
            .return_const(Ok(status(changes)));
        mocks
    }

    /// What this one does, `abc1` being the stash.
    fn expect_run(&mut self, action: &StashAction) {
        match action {
            StashAction::Save { .. } => unreachable!("it has tests of its own"),
            StashAction::Apply { .. } => {
                let apply = self.apply.expect_execute();
                apply
                    .withf(|input| (input.dir, input.id) == ("/code/app", "abc1"))
                    .times(1)
                    .returning(|_| Ok(()));
            }
            StashAction::Pop { .. } => {
                let pop = self.pop.expect_execute();
                pop.withf(|input| (input.dir, input.id) == ("/code/app", "abc1"))
                    .times(1)
                    .returning(|_| Ok(()));
            }
            StashAction::Drop { .. } => {
                let drop = self.drop.expect_execute();
                drop.withf(|input| (input.dir, input.id) == ("/code/app", "abc1"))
                    .times(1)
                    .returning(|_| Ok(()));
            }
            StashAction::Clear => {
                let clear = self.clear.expect_execute();
                clear.with(eq("/code/app")).times(1).returning(|_| Ok(()));
            }
        }
    }

    fn expect_saved(&mut self, message: Option<&'static str>, scope: StashScope) {
        self.save
            .expect_execute()
            .withf(move |input| (input.dir, input.message, input.scope) == ("/code/app", message, scope))
            .times(1)
            .returning(|_| Ok(()));
    }

    fn expect_announced(&mut self) {
        self.announce
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .return_const(());
    }

    /// The change is announced, and the stashes read after it.
    fn expect_changed(&mut self) {
        self.expect_announced();
        self.list_stashes
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .returning(|_| Ok(vec![stash()]));
    }

    async fn run(self, action: StashAction) -> Result<(RepoStatus, Vec<Stash>), DomainError> {
        let use_case = ChangeStashUseCase::new(ChangeStashUseCaseDeps {
            dir: Arc::new(self.dir),
            announce: Arc::new(self.announce),
            get_status: Arc::new(self.get_status),
            list_stashes: Arc::new(self.list_stashes),
            save: Arc::new(self.save),
            apply: Arc::new(self.apply),
            pop: Arc::new(self.pop),
            drop: Arc::new(self.drop),
            clear: Arc::new(self.clear),
        });
        let target = TARGET;
        let response = use_case
            .execute(ChangeStashUseCaseRequest { target, action })
            .await?;
        Ok((response.status, response.stashes))
    }
}

fn status(changes: &[(ChangeKind, bool)]) -> RepoStatus {
    RepoStatus {
        changes: changes
            .iter()
            .map(|&(kind, staged)| FileChange {
                path: "a.rs".into(),
                kind,
                staged,
                added: 1,
                removed: 0,
            })
            .collect(),
        ..RepoStatus::default()
    }
}

fn stash() -> Stash {
    Stash {
        id: "abc1".into(),
        message: "half-done login".into(),
        time: OffsetDateTime::UNIX_EPOCH,
    }
}

fn save(message: Option<&str>, scope: StashScope) -> StashAction {
    StashAction::Save {
        message: message.map(String::from),
        scope,
    }
}

#[tokio::test]
async fn changes_the_scope_covers_are_saved() {
    for (change, scope) in [
        (EDITED, StashScope::Tracked),
        (UNTRACKED, StashScope::All),
        (STAGED, StashScope::Staged),
    ] {
        let mut mocks = Mocks::with_changes(&[change]);
        mocks.expect_saved(None, scope);
        mocks.expect_changed();

        let result = mocks.run(save(None, scope)).await;

        assert_eq!(result, Ok((status(&[change]), vec![stash()])), "{scope:?}");
    }
}

/// Git would call it a success, and the user would think the work is safe.
#[tokio::test]
async fn saving_is_refused_when_the_scope_covers_no_change() {
    for (changes, scope) in [
        (vec![], StashScope::All),
        (vec![UNTRACKED], StashScope::Tracked),
        (vec![EDITED, UNTRACKED], StashScope::Staged),
    ] {
        let mut mocks = Mocks::with_changes(&changes);
        mocks.announce.expect_execute().return_const(());

        let error = mocks.run(save(None, scope)).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{scope:?}");
        assert!(error.message.contains("there are no changes to stash"), "{error}");
    }
}

#[tokio::test]
async fn a_blank_message_is_left_for_git_to_write() {
    for (message, expected) in [("  half-done login ", Some("half-done login")), ("  ", None)] {
        let mut mocks = Mocks::with_changes(&[EDITED]);
        mocks.expect_saved(expected, StashScope::All);
        mocks.expect_changed();

        let result = mocks.run(save(Some(message), StashScope::All)).await;

        assert_eq!(result, Ok((status(&[EDITED]), vec![stash()])), "{message:?}");
    }
}

/// Popping, applying and dropping are easy to mix up, and two of them lose the stash.
#[tokio::test]
async fn a_saved_stash_is_brought_back_or_forgotten_as_asked() {
    let id = || "abc1".to_string();
    for action in [
        StashAction::Apply { id: id() },
        StashAction::Pop { id: id() },
        StashAction::Drop { id: id() },
        StashAction::Clear,
    ] {
        let mut mocks = Mocks::with_changes(&[]);
        mocks.expect_run(&action);
        mocks.expect_changed();

        let result = mocks.run(action.clone()).await;

        assert_eq!(result, Ok((status(&[]), vec![stash()])), "{action:?}");
    }
}

/// Its changes are in the files.
#[tokio::test]
async fn a_stash_that_conflicts_is_announced_though_it_fails() {
    let mut mocks = Mocks::with_changes(&[]);
    mocks
        .pop
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("conflict in a.rs")));
    mocks.expect_announced();

    let error = mocks
        .run(StashAction::Pop { id: "abc1".into() })
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
