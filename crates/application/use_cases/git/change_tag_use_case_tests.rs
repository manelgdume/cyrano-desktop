use super::*;
use crate::request::GitTarget;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::{MockAnnounceChangesService, MockResolveRepoDirService};
use cyrano_domain::entities::{ProjectId, SessionId, Tag};
use cyrano_domain::ports::{MockCreateTag, MockDeleteRemoteTag, MockDeleteTag, MockListTags, MockPushTags};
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
    list: MockListTags,
    create: MockCreateTag,
    delete: MockDeleteTag,
    delete_remote: MockDeleteRemoteTag,
    push: MockPushTags,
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

    /// `v1` is created with this message.
    fn expect_created(&mut self, message: Option<&'static str>) {
        self.create
            .expect_execute()
            .withf(move |input| (input.dir, input.name, input.message) == ("/code/app", "v1", message))
            .times(1)
            .returning(|_| Ok(()));
    }

    /// The change is announced, and the tags read after it.
    fn expect_changed(&mut self) {
        self.announce
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .return_const(());
        self.list
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .returning(|_| Ok(vec![tag()]));
    }

    async fn run(self, action: TagAction) -> Result<Vec<Tag>, DomainError> {
        let use_case = ChangeTagUseCase::new(ChangeTagUseCaseDeps {
            dir: Arc::new(self.dir),
            announce: Arc::new(self.announce),
            list: Arc::new(self.list),
            create: Arc::new(self.create),
            delete: Arc::new(self.delete),
            delete_remote: Arc::new(self.delete_remote),
            push: Arc::new(self.push),
        });
        let target = TARGET;
        let response = use_case
            .execute(ChangeTagUseCaseRequest { target, action })
            .await?;
        Ok(response.tags)
    }
}

fn tag() -> Tag {
    Tag {
        name: "v2".into(),
        summary: "Second release".into(),
    }
}

fn create(name: &str, message: Option<&str>) -> TagAction {
    TagAction::Create {
        name: name.into(),
        message: message.map(String::from),
    }
}

fn delete(name: &str) -> TagAction {
    TagAction::Delete { name: name.into() }
}

fn delete_remote(remote: &str, name: &str) -> TagAction {
    TagAction::DeleteRemote {
        remote: remote.into(),
        name: name.into(),
    }
}

/// With a message git makes another kind of tag, and refuses an empty one.
#[tokio::test]
async fn a_tag_is_created_with_its_message_unless_it_is_blank() {
    for (message, expected) in [
        (None, None),
        (Some(" First release "), Some("First release")),
        (Some("  "), None),
    ] {
        let mut mocks = Mocks::in_repository();
        mocks.expect_created(expected);
        mocks.expect_changed();

        let tags = mocks.run(create(" v1 ", message)).await;

        assert_eq!(tags, Ok(vec![tag()]), "{message:?}");
    }
}

#[tokio::test]
async fn a_tag_is_deleted_here() {
    let mut mocks = Mocks::in_repository();
    mocks
        .delete
        .expect_execute()
        .withf(|input| (input.dir, input.name) == ("/code/app", "v1"))
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_changed();

    let tags = mocks.run(delete(" v1 ")).await;

    assert_eq!(tags, Ok(vec![tag()]));
}

#[tokio::test]
async fn a_tag_is_deleted_from_a_remote() {
    let mut mocks = Mocks::in_repository();
    mocks
        .delete_remote
        .expect_execute()
        .withf(|input| (input.dir, input.remote, input.name) == ("/code/app", "origin", "v1"))
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_changed();

    let tags = mocks.run(delete_remote(" origin ", " v1 ")).await;

    assert_eq!(tags, Ok(vec![tag()]));
}

#[tokio::test]
async fn the_tags_are_pushed() {
    let mut mocks = Mocks::in_repository();
    mocks
        .push
        .expect_execute()
        .with(eq("/code/app"))
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_changed();

    let tags = mocks.run(TagAction::Push).await;

    assert_eq!(tags, Ok(vec![tag()]));
}

#[tokio::test]
async fn a_name_git_could_read_as_an_option_is_refused() {
    for (action, reason) in [
        (create("-d", None), "tag: \"-d\" is not a valid name"),
        (delete("a b"), "tag: \"a b\" is not a valid name"),
        (
            delete_remote("--all", "v1"),
            "remote: \"--all\" is not a valid name",
        ),
        (delete_remote("origin", ""), "tag: \"\" is not a valid name"),
    ] {
        let error = Mocks::in_repository().run(action.clone()).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{action:?}");
        assert!(error.message.contains(reason), "{action:?}: {error}");
    }
}

#[tokio::test]
async fn a_tag_that_could_not_change_is_not_announced() {
    let mut mocks = Mocks::in_repository();
    mocks
        .delete
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("tag 'v1' not found")));

    let error = mocks.run(delete("v1")).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
