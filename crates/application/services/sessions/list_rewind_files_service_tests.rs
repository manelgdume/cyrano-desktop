use super::*;
use cyrano_domain::entities::{MessageId, Project, ProjectId, SessionId};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{MockListCheckpointChanges, MockListCheckpoints};
use cyrano_domain::value_objects::{Block, Role};
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));

#[derive(Default)]
struct Mocks {
    list_checkpoints: MockListCheckpoints,
    list_changes: MockListCheckpointChanges,
}

impl Mocks {
    /// The session, in the project folder, has these checkpoints.
    fn with_checkpoints(names: &[CheckpointName]) -> Self {
        let mut mocks = Self::default();
        let names: Vec<_> = names.iter().map(|name| name.as_str().to_string()).collect();
        mocks
            .list_checkpoints
            .expect_execute()
            .withf(|input| (input.dir, input.prefix) == ("/code/app", &format!("{SESSION}/")))
            .times(1)
            .return_const(Ok(names));
        mocks
    }

    /// These files changed from one checkpoint to another, or to now.
    fn expect_changes(&mut self, from: CheckpointName, to: Option<CheckpointName>, paths: &[&str]) {
        let paths: Vec<_> = paths.iter().map(|path| path.to_string()).collect();
        self.list_changes
            .expect_execute()
            .withf(move |input| {
                input.dir == "/code/app"
                    && input.from == from.as_str()
                    && input.to == to.as_ref().map(CheckpointName::as_str)
            })
            .times(1)
            .return_const(Ok(paths));
    }

    /// The files to take back when prompts 1 and 2 are dropped, with the reply between them.
    async fn list(self) -> Result<ListRewindFilesServiceResponse, DomainError> {
        let service = ListRewindFilesService::new(ListRewindFilesServiceDeps {
            list_checkpoints: Arc::new(self.list_checkpoints),
            list_changes: Arc::new(self.list_changes),
        });
        let session = Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH);
        let project = Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap();
        let dropped = [
            message(1, Role::User),
            message(9, Role::Assistant),
            message(2, Role::User),
        ];
        service
            .execute(ListRewindFilesServiceRequest {
                session: &session,
                project: &project,
                dropped: &dropped,
            })
            .await
    }
}

fn message(number: u128, role: Role) -> Message {
    Message {
        id: MessageId(Uuid::from_u128(number)),
        session_id: SESSION,
        role,
        blocks: vec![Block::Text { text: "hi".into() }],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

fn before(prompt: u128) -> CheckpointName {
    CheckpointName::before_message(SESSION, MessageId(Uuid::from_u128(prompt)))
}

fn after(prompt: u128) -> CheckpointName {
    CheckpointName::after_message(SESSION, MessageId(Uuid::from_u128(prompt)))
}

fn files(
    checkpoint: CheckpointName,
    restored: &[&str],
    by_others: &[&str],
) -> ListRewindFilesServiceResponse {
    let owned = |paths: &[&str]| paths.iter().map(|path| path.to_string()).collect();
    ListRewindFilesServiceResponse {
        checkpoint: Some(checkpoint),
        restored: owned(restored),
        edited_by_others: owned(by_others),
    }
}

#[tokio::test]
async fn only_what_the_agent_changed_goes_back() {
    let mut mocks = Mocks::with_checkpoints(&[before(1), after(1), before(2), after(2)]);
    mocks.expect_changes(before(1), Some(after(1)), &["a.rs"]);
    mocks.expect_changes(after(1), Some(before(2)), &["mine.rs"]);
    mocks.expect_changes(before(2), Some(after(2)), &["b.rs"]);
    mocks.expect_changes(after(2), None, &["notes.md"]);
    mocks.expect_changes(before(1), None, &["a.rs", "b.rs", "mine.rs", "notes.md"]);

    let listed = mocks.list().await;

    assert_eq!(listed, Ok(files(before(1), &["a.rs", "b.rs"], &[])));
}

#[tokio::test]
async fn what_someone_else_changed_too_is_told() {
    let mut mocks = Mocks::with_checkpoints(&[before(1), after(1), before(2), after(2)]);
    mocks.expect_changes(before(1), Some(after(1)), &["a.rs"]);
    mocks.expect_changes(after(1), Some(before(2)), &["b.rs"]);
    mocks.expect_changes(before(2), Some(after(2)), &["b.rs", "c.rs"]);
    mocks.expect_changes(after(2), None, &["c.rs"]);
    mocks.expect_changes(before(1), None, &["a.rs", "b.rs", "c.rs"]);

    let listed = mocks.list().await;

    assert_eq!(
        listed,
        Ok(files(before(1), &["a.rs", "b.rs", "c.rs"], &["b.rs", "c.rs"]))
    );
}

#[tokio::test]
async fn a_file_that_is_already_as_it_was_is_left_out() {
    let mut mocks = Mocks::with_checkpoints(&[before(2), after(2)]);
    mocks.expect_changes(before(2), Some(after(2)), &["a.rs", "b.rs"]);
    mocks.expect_changes(after(2), None, &["a.rs"]);
    mocks.expect_changes(before(2), None, &["b.rs"]);

    let listed = mocks.list().await;

    assert_eq!(listed, Ok(files(before(2), &["b.rs"], &[])));
}

/// Git failed then: nobody saw where its work ended.
#[tokio::test]
async fn all_that_changed_after_a_turn_without_end_counts_as_the_agents() {
    let mut mocks = Mocks::with_checkpoints(&[before(1), before(2)]);
    mocks.expect_changes(before(1), Some(before(2)), &["a.rs"]);
    mocks.expect_changes(before(2), None, &["b.rs"]);
    mocks.expect_changes(before(1), None, &["a.rs", "b.rs"]);

    let listed = mocks.list().await;

    assert_eq!(listed, Ok(files(before(1), &["a.rs", "b.rs"], &[])));
}

#[tokio::test]
async fn without_checkpoints_nothing_goes_back() {
    let mocks = Mocks::with_checkpoints(&[]);

    let listed = mocks.list().await;

    assert_eq!(listed, Ok(ListRewindFilesServiceResponse::default()));
}

#[tokio::test]
async fn a_failure_of_git_is_told() {
    let mut mocks = Mocks::with_checkpoints(&[before(1)]);
    mocks
        .list_changes
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("disk full")));

    let error = mocks.list().await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
