use super::*;
use crate::response::{
    GetSessionServiceResponse, StoreAttachmentsServiceResponse, UpdateSessionServiceResponse,
};
use crate::services::{
    MockGetSessionService, MockStartAgentService, MockStoreAttachmentsService, MockUpdateSessionService,
};
use cyrano_domain::entities::{AgentRunId, AttachmentId, NewAttachment, ProjectId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::ports::{MockCurrentTime, MockGenerateId};
use cyrano_domain::repositories::MockAgentRunRepository;
use cyrano_domain::value_objects::{AgentRunEnd, AgentRunState, AttachmentFormat};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

/// Branches made for it end in `abcd`.
const SESSION: SessionId = SessionId(Uuid::from_u128(0xabcd));
const NEW_MESSAGE: MessageId = MessageId(Uuid::from_u128(2));
const LATER: OffsetDateTime = OffsetDateTime::UNIX_EPOCH.saturating_add(Duration::HOUR);

#[derive(Default)]
struct Mocks {
    get_session: MockGetSessionService,
    runs: MockAgentRunRepository,
    store_attachments: MockStoreAttachmentsService,
    start_agent: MockStartAgentService,
    update_session: MockUpdateSessionService,
    ids: MockGenerateId,
    clock: MockCurrentTime,
    order: Sequence,
}

impl Mocks {
    /// `SESSION` is like this. The message is `NEW_MESSAGE`, sent at `LATER`.
    fn with_session(session: Session) -> Self {
        Self::with_session_changing(session.clone(), session)
    }

    /// `SESSION` is one way at first and another once the files sent are kept.
    fn with_session_changing(first: Session, then: Session) -> Self {
        let mut mocks = Self::default();
        let mut reads = [first].into_iter().chain(std::iter::repeat(then));
        mocks
            .get_session
            .expect_execute()
            .withf(|request| request.id == SESSION)
            .returning(move |_| {
                Ok(GetSessionServiceResponse {
                    session: reads.next().unwrap(),
                })
            });
        mocks.ids.expect_execute().return_const(NEW_MESSAGE.0);
        mocks.clock.expect_execute().return_const(LATER);
        mocks
    }

    /// Its agent last did this.
    fn with_last_run(mut self, state: Option<AgentRunState>) -> Self {
        let run = state.map(|state| AgentRun {
            state,
            context_tokens: 500,
            ..AgentRun::new(
                AgentRunId(Uuid::nil()),
                SESSION,
                MessageId(Uuid::nil()),
                OffsetDateTime::UNIX_EPOCH,
            )
        });
        self.runs
            .expect_get_last()
            .with(eq(SESSION))
            .times(1)
            .return_const(Ok(run));
        self
    }

    /// The files sent, by name, are kept.
    fn expect_files_kept(&mut self, names: &'static [&'static str]) {
        self.store_attachments
            .expect_execute()
            .withf(move |request| request.session_id == SESSION && request.files == files(names))
            .times(1)
            .returning(move |_| {
                let attachments = names.iter().map(|name| attachment(name)).collect();
                Ok(StoreAttachmentsServiceResponse { attachments })
            });
    }

    /// Then the session gets this title, and this branch if any.
    fn expect_named(&mut self, title: &str, branch: Option<&str>) {
        let changes = SessionChanges {
            title: Some(title.into()),
            branch: branch.map(String::from),
            ..SessionChanges::default()
        };
        self.update_session
            .expect_execute()
            .withf(move |request| request.session_id == SESSION && request.changes == changes)
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|_| {
                Ok(UpdateSessionServiceResponse {
                    session: named_session(),
                })
            });
    }

    /// Then the agent starts on this prompt, or not.
    fn expect_started(&mut self, prompt: &Message, context_tokens: u64, started: Result<(), DomainError>) {
        let prompt = prompt.clone();
        self.start_agent
            .expect_execute()
            .withf(move |request| request.prompt == prompt && request.context_tokens == context_tokens)
            .times(1)
            .in_sequence(&mut self.order)
            .return_const(started);
    }

    /// Sends a text with files of these names.
    async fn send(self, text: &str, names: &[&str]) -> Result<Message, DomainError> {
        let use_case = SendMessageUseCase::new(SendMessageUseCaseDeps {
            get_session: Arc::new(self.get_session),
            runs: Arc::new(self.runs),
            store_attachments: Arc::new(self.store_attachments),
            start_agent: Arc::new(self.start_agent),
            update_session: Arc::new(self.update_session),
            ids: Arc::new(self.ids),
            clock: Arc::new(self.clock),
        });
        let request = SendMessageUseCaseRequest {
            session_id: SESSION,
            text: text.into(),
            attachments: files(names),
        };
        Ok(use_case.execute(request).await?.message)
    }
}

/// Without a title of its own yet.
fn new_session() -> Session {
    Session::new(SESSION, ProjectId(Uuid::nil()), OffsetDateTime::UNIX_EPOCH)
}

fn named_session() -> Session {
    Session {
        title: "Login".into(),
        branch: Some("agent/login".into()),
        ..new_session()
    }
}

fn session_with_worktree() -> Session {
    Session {
        branch: Some("agent/task-1".into()),
        worktree_path: Some("/wt/a".into()),
        ..new_session()
    }
}

fn files(names: &[&str]) -> Vec<NewAttachment> {
    let file = |name: &&str| NewAttachment {
        name: name.to_string(),
        data: vec![1, 2, 3],
    };
    names.iter().map(file).collect()
}

fn attachment(name: &str) -> Attachment {
    Attachment {
        id: AttachmentId(Uuid::from_u128(3)),
        name: name.into(),
        format: AttachmentFormat::Png,
        size: 3,
    }
}

fn file_block(name: &str) -> Block {
    Block::Attachment {
        attachment: attachment(name),
    }
}

fn text_block(text: &str) -> Block {
    Block::Text { text: text.into() }
}

fn prompt(blocks: Vec<Block>) -> Message {
    Message {
        id: NEW_MESSAGE,
        session_id: SESSION,
        role: Role::User,
        blocks,
        model: None,
        usage: None,
        provider_state: None,
        created_at: LATER,
    }
}

#[tokio::test]
async fn the_agent_starts_on_the_prompt() {
    let expected = prompt(vec![text_block("Fix it")]);
    let mut mocks = Mocks::with_session(named_session()).with_last_run(None);
    mocks.expect_files_kept(&[]);
    mocks.expect_started(&expected, 0, Ok(()));

    let message = mocks.send("  Fix it \n", &[]).await;

    assert_eq!(message, Ok(expected));
}

#[tokio::test]
async fn files_go_before_the_text() {
    let expected = prompt(vec![
        file_block("login.png"),
        file_block("home.png"),
        text_block("Fix them"),
    ]);
    let mut mocks = Mocks::with_session(named_session()).with_last_run(None);
    mocks.expect_files_kept(&["login.png", "home.png"]);
    mocks.expect_started(&expected, 0, Ok(()));

    let message = mocks.send("Fix them", &["login.png", "home.png"]).await;

    assert_eq!(message, Ok(expected));
}

#[tokio::test]
async fn the_first_line_of_the_first_prompt_names_the_session_and_its_branch() {
    let long = "ñ".repeat(70);
    for (text, title, branch) in [
        ("Fix it\nplease", "Fix it", "agent/fix-it-abcd"),
        (&long, &long[..120], "agent/task-abcd"),
    ] {
        let mut mocks = Mocks::with_session(new_session()).with_last_run(None);
        mocks.expect_files_kept(&[]);
        mocks.expect_named(title, Some(branch));
        mocks.expect_started(&prompt(vec![text_block(text)]), 0, Ok(()));

        let result = mocks.send(text, &[]).await;

        assert_eq!(result.map(|message| message.text()), Ok(text.into()));
    }
}

#[tokio::test]
async fn a_prompt_with_no_text_takes_its_title_from_the_first_file() {
    let expected = prompt(vec![file_block("login.png"), file_block("home.png")]);
    let mut mocks = Mocks::with_session(new_session()).with_last_run(None);
    mocks.expect_files_kept(&["login.png", "home.png"]);
    mocks.expect_named("login.png", Some("agent/login-png-abcd"));
    mocks.expect_started(&expected, 0, Ok(()));

    let message = mocks.send(" ", &["login.png", "home.png"]).await;

    assert_eq!(message, Ok(expected));
}

#[tokio::test]
async fn a_branch_that_is_checked_out_keeps_its_name() {
    let expected = prompt(vec![text_block("Fix it")]);
    let mut mocks = Mocks::with_session(session_with_worktree()).with_last_run(None);
    mocks.expect_files_kept(&[]);
    mocks.expect_named("Fix it", None);
    mocks.expect_started(&expected, 0, Ok(()));

    let message = mocks.send("Fix it", &[]).await;

    assert_eq!(message, Ok(expected));
}

#[tokio::test]
async fn a_title_the_user_gives_while_the_files_are_kept_stays() {
    let expected = prompt(vec![file_block("login.png"), text_block("Fix it")]);
    let mut mocks = Mocks::with_session_changing(new_session(), named_session()).with_last_run(None);
    mocks.expect_files_kept(&["login.png"]);
    mocks.expect_started(&expected, 0, Ok(()));

    let message = mocks.send("Fix it", &["login.png"]).await;

    assert_eq!(message, Ok(expected));
}

#[tokio::test]
async fn a_second_prompt_is_refused_while_the_agent_works() {
    let mocks = Mocks::with_session(new_session()).with_last_run(Some(AgentRunState::Running));

    let error = mocks.send("Hi", &["login.png"]).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Conflict);
}

/// The meter of the context does not go back to nothing.
#[tokio::test]
async fn the_next_run_starts_from_what_the_conversation_takes_up() {
    let expected = prompt(vec![text_block("And now this")]);
    let ended = AgentRunState::Ended(AgentRunEnd::Replied);
    let mut mocks = Mocks::with_session(named_session()).with_last_run(Some(ended));
    mocks.expect_files_kept(&[]);
    mocks.expect_started(&expected, 500, Ok(()));

    let message = mocks.send("And now this", &[]).await;

    assert_eq!(message, Ok(expected));
}

#[tokio::test]
async fn an_empty_prompt_is_refused() {
    let error = Mocks::default().send(" \n ", &[]).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("must not be empty"), "{error}");
}

#[tokio::test]
async fn nothing_is_sent_nor_named_with_a_file_that_is_refused() {
    let refused = DomainError::new(ErrorKind::InvalidInput, "app.exe can't be attached");
    let answer = refused.clone();
    let mut mocks = Mocks::with_session(new_session()).with_last_run(None);
    mocks
        .store_attachments
        .expect_execute()
        .times(1)
        .returning(move |_| Err(answer.clone()));

    let message = mocks.send("Hi", &["app.exe"]).await;

    assert_eq!(message, Err(refused));
}

#[tokio::test]
async fn a_prompt_whose_agent_does_not_start_is_not_sent() {
    let full = DomainError::from(StorageError::unavailable("disk full"));
    let mut mocks = Mocks::with_session(named_session()).with_last_run(None);
    mocks.expect_files_kept(&[]);
    mocks.expect_started(&prompt(vec![text_block("Fix it")]), 0, Err(full.clone()));

    let message = mocks.send("Fix it", &[]).await;

    assert_eq!(message, Err(full));
}
