use super::*;
use crate::request::GitTarget;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::{MockAnnounceChangesService, MockResolveRepoDirService};
use cyrano_domain::entities::{ProjectId, Remote, SessionId};
use cyrano_domain::exceptions::GitResult;
use cyrano_domain::ports::{MockCreateRemote, MockDeleteRemote, MockFetchRemote, MockListRemotes};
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
    list: MockListRemotes,
    add: MockCreateRemote,
    remove: MockDeleteRemote,
    fetch: MockFetchRemote,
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

    /// `fork` is added, and fetching it gives this.
    fn expect_added(&mut self, fetched: GitResult<()>) {
        self.add
            .expect_execute()
            .withf(|input| (input.dir, input.name, input.url) == ("/code/app", "fork", "https://host/app"))
            .times(1)
            .returning(|_| Ok(()));
        self.fetch
            .expect_execute()
            .withf(|input| input.dir == "/code/app" && *input.scope == FetchScope::Remote("fork".into()))
            .times(1)
            .return_const(fetched);
    }

    /// The change is announced, and these are the remotes after it.
    fn expect_changed(&mut self, remotes: Vec<Remote>) {
        self.announce
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .return_const(());
        self.list
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .return_const(Ok(remotes));
    }

    /// The remotes left, and why fetching failed.
    async fn run(self, action: RemoteAction) -> Result<(Vec<Remote>, Option<String>), DomainError> {
        let use_case = ChangeRemoteUseCase::new(ChangeRemoteUseCaseDeps {
            dir: Arc::new(self.dir),
            announce: Arc::new(self.announce),
            list: Arc::new(self.list),
            add: Arc::new(self.add),
            remove: Arc::new(self.remove),
            fetch: Arc::new(self.fetch),
        });
        let target = TARGET;
        let response = use_case
            .execute(ChangeRemoteUseCaseRequest { target, action })
            .await?;
        Ok((response.remotes, response.fetch_error))
    }
}

fn fork() -> Remote {
    Remote {
        name: "fork".into(),
        url: "https://host/app".into(),
    }
}

fn add(name: &str, url: &str) -> RemoteAction {
    RemoteAction::Add {
        name: name.into(),
        url: url.into(),
    }
}

fn remove(name: &str) -> RemoteAction {
    RemoteAction::Remove { name: name.into() }
}

#[tokio::test]
async fn a_new_remote_is_added_and_its_branches_fetched() {
    let mut mocks = Mocks::in_repository();
    mocks.expect_added(Ok(()));
    mocks.expect_changed(vec![fork()]);

    let result = mocks.run(add(" fork ", " https://host/app ")).await;

    assert_eq!(result, Ok((vec![fork()], None)));
}

#[tokio::test]
async fn a_new_remote_that_cannot_be_fetched_stays_and_says_why() {
    let mut mocks = Mocks::in_repository();
    mocks.expect_added(Err(GitError::command_failed("it stopped")));
    mocks.expect_changed(vec![fork()]);

    let (remotes, fetch_error) = mocks.run(add("fork", "https://host/app")).await.unwrap();

    assert_eq!(remotes, [fork()]);
    assert_eq!(fetch_error.as_deref(), Some("git failed: it stopped"));
}

#[tokio::test]
async fn a_remote_that_cannot_be_added_is_neither_fetched_nor_announced() {
    let mut mocks = Mocks::in_repository();
    mocks
        .add
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("remote fork already exists")));

    let error = mocks.run(add("fork", "https://host/app")).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

#[tokio::test]
async fn a_removed_remote_is_forgotten_without_fetching() {
    let mut mocks = Mocks::in_repository();
    mocks
        .remove
        .expect_execute()
        .withf(|input| (input.dir, input.name) == ("/code/app", "fork"))
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_changed(Vec::new());

    let result = mocks.run(remove(" fork ")).await;

    assert_eq!(result, Ok((Vec::new(), None)));
}

#[tokio::test]
async fn names_and_addresses_git_could_misread_are_refused() {
    let no_address = "url: must be the address of a repository";
    for (action, reason) in [
        (
            add("-f", "https://host/app"),
            "remote: \"-f\" is not a valid name",
        ),
        (add("fork", "  "), no_address),
        (add("fork", " --upload-pack=x"), no_address),
        (remove("a b"), "remote: \"a b\" is not a valid name"),
    ] {
        let error = Mocks::in_repository().run(action.clone()).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{action:?}");
        assert!(error.message.contains(reason), "{action:?}: {error}");
    }
}
