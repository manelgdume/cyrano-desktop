use super::*;
use crate::response::{GetProjectServiceResponse, GetSessionServiceResponse, ListRewindFilesServiceResponse};
use crate::services::{MockGetProjectService, MockGetSessionService, MockListRewindFilesService};
use cyrano_domain::entities::{MessageId, Project, ProjectId, Session, SessionId};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::repositories::MockMessageRepository;
use cyrano_domain::value_objects::{Block, Role};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));
const SESSION: SessionId = SessionId(Uuid::from_u128(2));
const FIRST_PROMPT: MessageId = MessageId(Uuid::from_u128(10));
const REPLY: MessageId = MessageId(Uuid::from_u128(11));
const SECOND_PROMPT: MessageId = MessageId(Uuid::from_u128(12));

#[derive(Default)]
struct Mocks {
    get_session: MockGetSessionService,
    get_project: MockGetProjectService,
    messages: MockMessageRepository,
    list_files: MockListRewindFilesService,
}

impl Mocks {
    /// `SESSION` has two prompts with a reply between them.
    fn with_conversation() -> Self {
        let mut mocks = Self::default();
        mocks
            .get_session
            .expect_execute()
            .withf(|request| request.id == SESSION)
            .times(1)
            .returning(|_| {
                let session = Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH);
                Ok(GetSessionServiceResponse { session })
            });
        mocks
            .messages
            .expect_list_by_session()
            .with(eq(SESSION))
            .times(1)
            .return_const(Ok(vec![
                message(FIRST_PROMPT, Role::User),
                message(REPLY, Role::Assistant),
                message(SECOND_PROMPT, Role::User),
            ]));
        mocks
            .get_project
            .expect_execute()
            .withf(|request| request.id == PROJECT)
            .returning(|_| {
                let project = Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH);
                Ok(GetProjectServiceResponse {
                    project: project.unwrap(),
                })
            });
        mocks
    }

    async fn list(self, message_id: MessageId) -> Result<ListRewindFilesUseCaseResponse, DomainError> {
        let use_case = ListRewindFilesUseCase::new(ListRewindFilesUseCaseDeps {
            get_session: Arc::new(self.get_session),
            get_project: Arc::new(self.get_project),
            messages: Arc::new(self.messages),
            list_files: Arc::new(self.list_files),
        });
        use_case
            .execute(ListRewindFilesUseCaseRequest {
                session_id: SESSION,
                message_id,
            })
            .await
    }
}

fn message(id: MessageId, role: Role) -> Message {
    Message {
        id,
        session_id: SESSION,
        role,
        blocks: vec![Block::Text { text: "hi".into() }],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

#[tokio::test]
async fn the_files_are_those_of_the_prompt_and_what_followed() {
    let mut mocks = Mocks::with_conversation();
    mocks
        .list_files
        .expect_execute()
        .withf(|request| {
            let dropped: Vec<_> = request.dropped.iter().map(|message| message.id).collect();
            (request.session.id, request.project.id) == (SESSION, PROJECT)
                && dropped == [FIRST_PROMPT, REPLY, SECOND_PROMPT]
        })
        .times(1)
        .returning(|_| {
            Ok(ListRewindFilesServiceResponse {
                checkpoint: None,
                restored: vec!["a.rs".into(), "b.rs".into()],
                edited_by_others: vec!["b.rs".into()],
            })
        });

    let listed = mocks.list(FIRST_PROMPT).await;

    let expected = ListRewindFilesUseCaseResponse {
        restored: vec!["a.rs".into(), "b.rs".into()],
        edited_by_others: vec!["b.rs".into()],
    };
    assert_eq!(listed, Ok(expected));
}

#[tokio::test]
async fn only_a_prompt_of_the_session_can_be_asked_about() {
    let mocks = Mocks::with_conversation();

    let error = mocks.list(REPLY).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[tokio::test]
async fn a_failure_of_git_is_told() {
    let mut mocks = Mocks::with_conversation();
    mocks
        .list_files
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("disk full").into()));

    let error = mocks.list(SECOND_PROMPT).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
