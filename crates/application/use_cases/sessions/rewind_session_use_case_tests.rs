use super::*;
use crate::response::{
    GetProjectServiceResponse, GetSessionServiceResponse, ListRewindFilesServiceResponse,
    StopAgentsServiceResponse, UpdateSessionServiceResponse,
};
use crate::services::{
    MockGetProjectService, MockGetSessionService, MockListRewindFilesService, MockStopAgentsService,
    MockUpdateSessionService,
};
use cyrano_domain::entities::{Attachment, AttachmentId, MessageId, ProjectId, SessionId};
use cyrano_domain::exceptions::{GitError, StorageError};
use cyrano_domain::ports::{MockEmitEvent, MockRestoreCheckpointFiles};
use cyrano_domain::repositories::{MockAttachmentRepository, MockMessageRepository};
use cyrano_domain::value_objects::{AttachmentFormat, Block, CheckpointName, Role};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));
const SESSION: SessionId = SessionId(Uuid::from_u128(2));
const FIRST_PROMPT: MessageId = MessageId(Uuid::from_u128(10));
const FIRST_REPLY: MessageId = MessageId(Uuid::from_u128(11));
const SECOND_PROMPT: MessageId = MessageId(Uuid::from_u128(12));
const THIRD_PROMPT: MessageId = MessageId(Uuid::from_u128(14));
const LATER: OffsetDateTime = OffsetDateTime::UNIX_EPOCH.saturating_add(Duration::HOUR);

/// What the user gets back: the session, the prompt and whether the files were restored.
type Rewound = (Session, String, bool);

#[derive(Default)]
struct Mocks {
    stop_agents: MockStopAgentsService,
    get_session: MockGetSessionService,
    update_session: MockUpdateSessionService,
    get_project: MockGetProjectService,
    messages: MockMessageRepository,
    attachments: MockAttachmentRepository,
    list_files: MockListRewindFilesService,
    restore: MockRestoreCheckpointFiles,
    events: MockEmitEvent,
    order: Sequence,
}

impl Mocks {
    /// Once its agent has stopped, `SESSION` is read and has this conversation.
    fn with_history(history: Vec<Message>) -> Self {
        let mut mocks = Self::default();
        mocks
            .stop_agents
            .expect_execute()
            .withf(|request| request.session_ids == [SESSION])
            .times(1)
            .in_sequence(&mut mocks.order)
            .returning(|_| Ok(StopAgentsServiceResponse { stopped: 1 }));
        mocks
            .get_session
            .expect_execute()
            .withf(|request| request.id == SESSION)
            .times(1)
            .in_sequence(&mut mocks.order)
            .returning(|_| Ok(GetSessionServiceResponse { session: session() }));
        mocks
            .messages
            .expect_list_by_session()
            .with(eq(SESSION))
            .times(1)
            .return_const(Ok(history));
        mocks
            .get_project
            .expect_execute()
            .withf(|request| request.id == PROJECT)
            .returning(|_| Ok(GetProjectServiceResponse { project: project() }));
        mocks
    }

    /// The files to take back, once `prompt` and what follows are dropped.
    fn expect_files(&mut self, prompt: MessageId, files: ListRewindFilesServiceResponse) {
        self.list_files
            .expect_execute()
            .withf(move |request| {
                (request.session.id, request.project.id, request.dropped[0].id) == (SESSION, PROJECT, prompt)
            })
            .times(1)
            .in_sequence(&mut self.order)
            .returning(move |_| Ok(files.clone()));
    }

    /// First, `a.rs`, the file the agent changed, goes back to how it was before the prompt.
    fn expect_files_restored(&mut self, prompt: MessageId) {
        self.expect_files(prompt, changed_since(prompt));
        self.restore
            .expect_execute()
            .withf(move |input| {
                input.dir == "/wt/a" && input.name == format!("{SESSION}/{prompt}") && input.paths == ["a.rs"]
            })
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|_| Ok(()));
    }

    /// Then this prompt and what follows leave the conversation, with these files. One that
    /// can't be deleted does not matter.
    fn expect_forgotten(&mut self, prompt: &Message, files: &[AttachmentId]) {
        self.messages
            .expect_delete_from()
            .with(eq(SESSION), eq(prompt.id))
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|_, _| Ok(()));
        for file in files {
            self.attachments
                .expect_delete()
                .with(eq(SESSION), eq(*file))
                .times(1)
                .in_sequence(&mut self.order)
                .returning(|_, _| Err(StorageError::unavailable("it is open")));
        }
    }

    /// The session is then like this, and the UI is told of its files.
    fn expect_rewound(&mut self, session: &Session) {
        let updated = session.clone();
        self.update_session
            .expect_execute()
            .withf(|request| request.session_id == SESSION && request.changes == SessionChanges::default())
            .times(1)
            .returning(move |_| {
                let session = updated.clone();
                Ok(UpdateSessionServiceResponse { session })
            });
        let changes = DomainEvent::ChangesUpdated {
            project_id: PROJECT,
            session_id: Some(SESSION),
        };
        self.events
            .expect_execute()
            .with(eq(changes))
            .times(1)
            .return_const(());
    }

    async fn rewind(self, message_id: MessageId) -> Result<Rewound, DomainError> {
        let use_case = RewindSessionUseCase::new(RewindSessionUseCaseDeps {
            stop_agents: Arc::new(self.stop_agents),
            get_session: Arc::new(self.get_session),
            update_session: Arc::new(self.update_session),
            get_project: Arc::new(self.get_project),
            messages: Arc::new(self.messages),
            attachments: Arc::new(self.attachments),
            list_files: Arc::new(self.list_files),
            restore: Arc::new(self.restore),
            events: Arc::new(self.events),
        });
        let request = RewindSessionUseCaseRequest {
            session_id: SESSION,
            message_id,
        };
        let rewound = use_case.execute(request).await?;
        Ok((rewound.session, rewound.prompt, rewound.files_restored))
    }
}

fn project() -> Project {
    Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap()
}

/// The agent changed `a.rs` since that prompt.
fn changed_since(prompt: MessageId) -> ListRewindFilesServiceResponse {
    ListRewindFilesServiceResponse {
        checkpoint: Some(CheckpointName::before_message(SESSION, prompt)),
        restored: vec!["a.rs".into()],
        edited_by_others: Vec::new(),
    }
}

/// In a worktree of its own.
fn session() -> Session {
    Session {
        worktree_path: Some("/wt/a".into()),
        ..Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH)
    }
}

fn message(id: MessageId, role: Role, block: Block) -> Message {
    let minutes = i64::try_from(id.as_uuid().as_u128()).unwrap();
    Message {
        id,
        session_id: SESSION,
        role,
        blocks: vec![block],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH + Duration::minutes(minutes),
    }
}

fn text(text: &str) -> Block {
    Block::Text { text: text.into() }
}

fn file(id: AttachmentId) -> Block {
    let attachment = Attachment {
        id,
        name: "login.png".into(),
        format: AttachmentFormat::Png,
        size: 3,
    };
    Block::Attachment { attachment }
}

fn first_prompt() -> Message {
    message(FIRST_PROMPT, Role::User, text("Add a cache"))
}

fn first_reply() -> Message {
    message(FIRST_REPLY, Role::Assistant, text("Done"))
}

fn second_prompt() -> Message {
    message(SECOND_PROMPT, Role::User, text("Now add tests"))
}

fn conversation() -> Vec<Message> {
    vec![first_prompt(), first_reply(), second_prompt()]
}

#[tokio::test]
async fn the_files_go_back_and_the_prompt_and_what_followed_leave_the_conversation() {
    let expected = Session {
        updated_at: LATER,
        ..session()
    };
    let mut mocks = Mocks::with_history(conversation());
    mocks.expect_files_restored(SECOND_PROMPT);
    mocks.expect_forgotten(&second_prompt(), &[]);
    mocks.expect_rewound(&expected);

    let rewound = mocks.rewind(SECOND_PROMPT).await;

    assert_eq!(rewound, Ok((expected, "Now add tests".into(), true)));
}

#[tokio::test]
async fn rewinding_to_the_first_prompt_cuts_it_all_even_without_a_checkpoint() {
    let expected = Session {
        updated_at: LATER,
        ..session()
    };
    let mut mocks = Mocks::with_history(conversation());
    mocks.expect_files(FIRST_PROMPT, ListRewindFilesServiceResponse::default());
    mocks.expect_forgotten(&first_prompt(), &[]);
    mocks.expect_rewound(&expected);

    let rewound = mocks.rewind(FIRST_PROMPT).await;

    assert_eq!(rewound, Ok((expected, "Add a cache".into(), false)));
}

#[tokio::test]
async fn only_the_attachments_of_what_is_dropped_are_deleted() {
    let [kept, dropped, last] = [90, 91, 92].map(|number| AttachmentId(Uuid::from_u128(number)));
    let only_a_file = message(SECOND_PROMPT, Role::User, file(dropped));
    let mut mocks = Mocks::with_history(vec![
        message(FIRST_PROMPT, Role::User, file(kept)),
        first_reply(),
        only_a_file.clone(),
        message(THIRD_PROMPT, Role::User, file(last)),
    ]);
    mocks.expect_files_restored(SECOND_PROMPT);
    mocks.expect_forgotten(&only_a_file, &[dropped, last]);
    mocks.expect_rewound(&Session {
        updated_at: LATER,
        ..session()
    });

    let rewound = mocks.rewind(SECOND_PROMPT).await;

    assert_eq!(rewound.map(|(_, prompt, _)| prompt), Ok(String::new()));
}

#[tokio::test]
async fn only_a_prompt_of_the_session_can_be_gone_back_to() {
    let tool_result = Block::ToolResult {
        tool_use_id: "t1".into(),
        content: "done".into(),
        is_error: false,
        attachments: vec![],
    };
    let history = vec![
        first_prompt(),
        first_reply(),
        message(SECOND_PROMPT, Role::User, tool_result),
    ];
    for (case, id) in [
        ("a reply", FIRST_REPLY),
        ("the result of a tool", SECOND_PROMPT),
        ("one of another session", THIRD_PROMPT),
    ] {
        let mocks = Mocks::with_history(history.clone());

        let error = mocks.rewind(id).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{case}");
        assert!(error.message.contains("not a prompt of this session"), "{error}");
    }
}

#[tokio::test]
async fn the_conversation_stays_if_the_files_can_not_be_restored() {
    let mut mocks = Mocks::with_history(conversation());
    mocks.expect_files(SECOND_PROMPT, changed_since(SECOND_PROMPT));
    mocks
        .restore
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("a file is in use")));

    let error = mocks.rewind(SECOND_PROMPT).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

/// It can be rewound again.
#[tokio::test]
async fn a_conversation_that_can_not_be_cut_keeps_its_attachments() {
    let mut mocks = Mocks::with_history(conversation());
    mocks.expect_files_restored(SECOND_PROMPT);
    mocks
        .messages
        .expect_delete_from()
        .times(1)
        .returning(|_, _| Err(StorageError::unavailable("disk full")));

    let error = mocks.rewind(SECOND_PROMPT).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
