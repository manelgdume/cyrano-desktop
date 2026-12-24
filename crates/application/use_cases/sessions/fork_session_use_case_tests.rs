use super::*;
use crate::response::{GetProjectServiceResponse, GetSessionServiceResponse, PrepareWorktreeServiceResponse};
use crate::services::{
    MockGetProjectService, MockGetSessionService, MockPrepareWorktreeService, MockPurgeSessionService,
};
use cyrano_domain::entities::{Attachment, AttachmentId, ProjectId};
use cyrano_domain::exceptions::{GitError, GitResult, StorageError};
use cyrano_domain::ports::{
    MockCurrentTime, MockDeleteCheckpoints, MockEmitEvent, MockGenerateId, MockHasCheckpoint,
    MockRestoreCheckpoint, MockSaveCheckpoint,
};
use cyrano_domain::repositories::{
    MockAgentRunRepository, MockAttachmentRepository, MockMessageRepository, MockSessionRepository,
    MockToolCallRepository,
};
use cyrano_domain::value_objects::{
    AgentMode, AgentRunState, AttachmentFormat, Block, Effort, ModelRef, Role, ToolCallStatus, ToolKind,
};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use serde_json::{json, Value};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));
const SOURCE: SessionId = SessionId(Uuid::from_u128(2));
const FIRST_PROMPT: MessageId = MessageId(Uuid::from_u128(10));
const FIRST_REPLY: MessageId = MessageId(Uuid::from_u128(11));
const SECOND_PROMPT: MessageId = MessageId(Uuid::from_u128(12));
const SECOND_REPLY: MessageId = MessageId(Uuid::from_u128(13));
const FIRST_RUN: AgentRunId = AgentRunId(Uuid::from_u128(40));
const SECOND_RUN: AgentRunId = AgentRunId(Uuid::from_u128(41));
const FIRST_FILE: AttachmentId = AttachmentId(Uuid::from_u128(20));
const SECOND_FILE: AttachmentId = AttachmentId(Uuid::from_u128(21));
/// The first of the new ids. The copied messages take the next ones, each prompt followed by its
/// run, and then the tool calls.
const FORK: SessionId = SessionId(Uuid::from_u128(0x1000));
const LATER: OffsetDateTime = OffsetDateTime::UNIX_EPOCH.saturating_add(Duration::HOUR);

/// What the user gets back: the fork, the prompt to edit and whether the files were copied.
type Forked = (Session, Option<String>, bool);

#[derive(Default)]
struct Mocks {
    get_session: MockGetSessionService,
    sessions: MockSessionRepository,
    get_project: MockGetProjectService,
    messages: MockMessageRepository,
    attachments: MockAttachmentRepository,
    runs: MockAgentRunRepository,
    tool_calls: MockToolCallRepository,
    worktrees: MockPrepareWorktreeService,
    purge: MockPurgeSessionService,
    save_checkpoint: MockSaveCheckpoint,
    has_checkpoint: MockHasCheckpoint,
    restore_checkpoint: MockRestoreCheckpoint,
    delete_checkpoints: MockDeleteCheckpoints,
    events: MockEmitEvent,
    ids: MockGenerateId,
    clock: MockCurrentTime,
    copies: Sequence,
}

impl Mocks {
    /// `SOURCE` is like this and has `conversation()`, whose second run is still going. New ids
    /// start at `FORK`.
    fn with_source(source: Session) -> Self {
        let mut mocks = Self::default();
        mocks
            .get_session
            .expect_execute()
            .withf(|request| request.id == SOURCE)
            .times(1)
            .returning(move |_| {
                let session = source.clone();
                Ok(GetSessionServiceResponse { session })
            });
        mocks
            .messages
            .expect_list_by_session()
            .with(eq(SOURCE))
            .returning(|_| Ok(conversation()));
        mocks
            .runs
            .expect_list_by_session()
            .with(eq(SOURCE))
            .returning(|_| Ok(vec![first_run(), second_run()]));
        mocks
            .get_project
            .expect_execute()
            .withf(|request| request.id == PROJECT)
            .returning(|_| Ok(GetProjectServiceResponse { project: project() }));
        let mut ids = (0x1000..).map(Uuid::from_u128);
        mocks.ids.expect_execute().returning(move || ids.next().unwrap());
        mocks.clock.expect_execute().return_const(LATER);
        mocks
    }

    /// The fork is saved like this before anything is copied into it.
    fn expect_saved(&mut self, fork: &Session) {
        self.sessions
            .expect_create()
            .with(eq(fork.clone()))
            .times(1)
            .in_sequence(&mut self.copies)
            .returning(|_| Ok(()));
    }

    /// The conversation is copied, whatever is in it.
    fn allow_copies(&mut self) {
        self.attachments.expect_copy().returning(|_, _, _| Ok(()));
        self.messages.expect_create().returning(|_| Ok(()));
        self.runs.expect_create().returning(|_, _| Ok(()));
        self.tool_calls.expect_list_by_session().returning(|_| Ok(vec![]));
    }

    /// This prompt is copied with its run, which ends like this, under the next two ids.
    fn expect_prompt_copied(&mut self, prompt: &Message, run: AgentRun, id: u128) {
        let prompt = Message {
            id: MessageId(Uuid::from_u128(id)),
            session_id: FORK,
            ..prompt.clone()
        };
        let run = AgentRun {
            id: AgentRunId(Uuid::from_u128(id + 1)),
            session_id: FORK,
            prompt_id: prompt.id,
            ..run
        };
        self.runs
            .expect_create()
            .with(eq(run), eq(prompt))
            .times(1)
            .in_sequence(&mut self.copies)
            .returning(|_, _| Ok(()));
    }

    fn expect_reply_copied(&mut self, reply: &Message, id: u128) {
        let copy = Message {
            id: MessageId(Uuid::from_u128(id)),
            session_id: FORK,
            ..reply.clone()
        };
        self.messages
            .expect_create()
            .with(eq(copy))
            .times(1)
            .in_sequence(&mut self.copies)
            .returning(|_| Ok(()));
    }

    /// Of the calls of the source, these are copied, each to this run, under the next ids.
    fn expect_calls_copied(&mut self, calls: Vec<(ToolCall, u128)>, first_id: u128) {
        self.tool_calls
            .expect_list_by_session()
            .with(eq(SOURCE))
            .times(1)
            .returning(|_| Ok(vec![call("t1", FIRST_RUN), open_call()]));
        for (id, (call, run_id)) in (first_id..).zip(calls) {
            let copy = ToolCall {
                id: ToolCallId(Uuid::from_u128(id)),
                session_id: FORK,
                run_id: AgentRunId(Uuid::from_u128(run_id)),
                ..call
            };
            self.tool_calls
                .expect_save()
                .with(eq(copy))
                .times(1)
                .returning(|_| Ok(()));
        }
    }

    /// The fork gets its own copy of this file.
    fn expect_file_copied(&mut self, file: AttachmentId) {
        self.attachments
            .expect_copy()
            .with(eq(file), eq(SOURCE), eq(FORK))
            .times(1)
            .returning(|_, _, _| Ok(()));
    }

    /// A checkpoint of the files of the source is made now, and goes once they are copied.
    fn expect_checkpoint_saved(&mut self, saved: GitResult<()>) {
        self.delete_checkpoints
            .expect_execute()
            .withf(|input| input.dir == "/wt/source" && input.prefix == fork_checkpoint())
            .times(usize::from(saved.is_ok()))
            .returning(|_| Err(GitError::command_failed("it stopped")));
        self.save_checkpoint
            .expect_execute()
            .withf(|input| input.dir == "/wt/source" && input.name == format!("{SOURCE}/fork-{FORK}"))
            .times(1)
            .return_const(saved);
    }

    /// The one made before this prompt is looked for.
    fn expect_checkpoint_of(&mut self, prompt: MessageId, found: GitResult<bool>) {
        self.has_checkpoint
            .expect_execute()
            .withf(move |input| input.dir == "/wt/source" && input.name == format!("{SOURCE}/{prompt}"))
            .times(1)
            .return_const(found);
    }

    /// A worktree is asked for, from this commit or branch; the fork gets it or not.
    fn expect_worktree(&mut self, start: Option<&str>, worktree_path: Option<&'static str>) {
        let start = start.map(String::from);
        self.worktrees
            .expect_execute()
            .withf(move |request| {
                request.session.id == FORK
                    && *request.project == project()
                    && request.start == start.as_deref()
            })
            .times(1)
            .returning(move |request| {
                let session = Session {
                    worktree_path: worktree_path.map(String::from),
                    ..request.session
                };
                Ok(PrepareWorktreeServiceResponse { session })
            });
    }

    /// The files of this checkpoint are put in the worktree of the fork.
    fn expect_files_restored(&mut self, checkpoint: String, restored: GitResult<bool>) {
        self.restore_checkpoint
            .expect_execute()
            .withf(move |input| input.dir == "/wt/fork" && input.name == checkpoint)
            .times(1)
            .return_const(restored);
    }

    fn expect_announced(&mut self, fork: &Session) {
        self.events
            .expect_execute()
            .with(eq(DomainEvent::SessionUpdated(fork.clone())))
            .times(1)
            .return_const(());
    }

    /// The fork, as far as it got, is deleted with all it has.
    fn expect_purged(&mut self, fork: Session, purged: Result<(), DomainError>) {
        self.purge
            .expect_execute()
            .withf(move |request| *request.session == fork)
            .times(1)
            .return_const(purged);
    }

    /// Forks `SOURCE`: all of it, or up to a prompt.
    async fn fork(self, message_id: Option<MessageId>) -> Result<Forked, DomainError> {
        let use_case = ForkSessionUseCase::new(ForkSessionUseCaseDeps {
            get_session: Arc::new(self.get_session),
            sessions: Arc::new(self.sessions),
            get_project: Arc::new(self.get_project),
            messages: Arc::new(self.messages),
            attachments: Arc::new(self.attachments),
            runs: Arc::new(self.runs),
            tool_calls: Arc::new(self.tool_calls),
            worktrees: Arc::new(self.worktrees),
            purge: Arc::new(self.purge),
            save_checkpoint: Arc::new(self.save_checkpoint),
            has_checkpoint: Arc::new(self.has_checkpoint),
            restore_checkpoint: Arc::new(self.restore_checkpoint),
            delete_checkpoints: Arc::new(self.delete_checkpoints),
            events: Arc::new(self.events),
            ids: Arc::new(self.ids),
            clock: Arc::new(self.clock),
        });
        let request = ForkSessionUseCaseRequest {
            session_id: SOURCE,
            message_id,
        };
        let forked = use_case.execute(request).await?;
        Ok((forked.session, forked.prompt, forked.files_copied))
    }
}

fn project() -> Project {
    Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap()
}

/// In a worktree of its own, with everything picked by the user.
fn source() -> Session {
    Session {
        title: "Cache".into(),
        branch: Some("agent/cache".into()),
        base_branch: Some("develop".into()),
        worktree_path: Some("/wt/source".into()),
        agent_mode: AgentMode::Plan,
        model: Some(ModelRef::new("openai", "gpt")),
        effort: Some(Effort::Low),
        fast: true,
        compact_at: Some(100_000),
        ..Session::new(SOURCE, PROJECT, OffsetDateTime::UNIX_EPOCH)
    }
}

/// A fork of the whole conversation, without its worktree yet.
fn fork() -> Session {
    Session {
        id: FORK,
        title: "Cache (fork)".into(),
        branch: Some("agent/cache-fork-00001000".into()),
        worktree_path: None,
        created_at: LATER,
        updated_at: LATER,
        ..source()
    }
}

fn fork_with_worktree() -> Session {
    Session {
        worktree_path: Some("/wt/fork".into()),
        ..fork()
    }
}

/// The checkpoint made when the whole session is forked.
fn fork_checkpoint() -> String {
    format!("{SOURCE}/fork-{FORK}")
}

/// The commit that checkpoint was taken on.
fn base_of(checkpoint: &str) -> String {
    format!("refs/cyrano/checkpoints/{checkpoint}^")
}

fn message(id: MessageId, role: Role, blocks: Vec<Block>) -> Message {
    Message {
        id,
        session_id: SOURCE,
        role,
        blocks,
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

fn prompt(id: MessageId, text: &str, file: AttachmentId) -> Message {
    let attachment = Attachment {
        id: file,
        name: "login.png".into(),
        format: AttachmentFormat::Png,
        size: 3,
    };
    let text = Block::Text { text: text.into() };
    message(id, Role::User, vec![Block::Attachment { attachment }, text])
}

/// The agent calls a tool.
fn reply(id: MessageId, tool_use_id: &str) -> Message {
    let tool_use = Block::ToolUse {
        id: tool_use_id.into(),
        name: "run_bash".into(),
        input: json!({}),
    };
    message(id, Role::Assistant, vec![tool_use])
}

fn conversation() -> Vec<Message> {
    vec![
        prompt(FIRST_PROMPT, "Add a cache", FIRST_FILE),
        reply(FIRST_REPLY, "t1"),
        prompt(SECOND_PROMPT, "Now add tests", SECOND_FILE),
        reply(SECOND_REPLY, "t2"),
    ]
}

fn first_run() -> AgentRun {
    let (start, end) = (OffsetDateTime::UNIX_EPOCH, AgentRunEnd::ReadyForReview);
    AgentRun {
        state: AgentRunState::Ended(end),
        context_tokens: 500,
        ..AgentRun::new(FIRST_RUN, SOURCE, FIRST_PROMPT, start)
    }
}

/// The agent is working on it.
fn second_run() -> AgentRun {
    AgentRun {
        state: AgentRunState::Running,
        ..AgentRun::new(SECOND_RUN, SOURCE, SECOND_PROMPT, OffsetDateTime::UNIX_EPOCH)
    }
}

/// The call the agent is waiting for.
fn open_call() -> ToolCall {
    ToolCall {
        output: None,
        status: ToolCallStatus::Running,
        ..call("t2", SECOND_RUN)
    }
}

fn call(tool_use_id: &str, run_id: AgentRunId) -> ToolCall {
    ToolCall {
        id: ToolCallId(Uuid::from_u128(30)),
        session_id: SOURCE,
        run_id,
        tool_use_id: tool_use_id.into(),
        name: "run_bash".into(),
        kind: ToolKind::Bash,
        input: Value::Null,
        output: Some("ok".into()),
        status: ToolCallStatus::Done,
        meta: Value::Null,
        started_at: OffsetDateTime::UNIX_EPOCH,
        finished_at: None,
    }
}

#[tokio::test]
async fn a_fork_has_the_modes_of_its_source_and_its_files_on_a_branch_of_its_own() {
    let mut mocks = Mocks::with_source(source());
    mocks.expect_saved(&fork());
    mocks.allow_copies();
    mocks.expect_checkpoint_saved(Ok(()));
    mocks.expect_worktree(Some(&base_of(&fork_checkpoint())), Some("/wt/fork"));
    mocks.expect_files_restored(fork_checkpoint(), Ok(true));
    mocks.expect_announced(&fork_with_worktree());

    let forked = mocks.fork(None).await;

    assert_eq!(forked, Ok((fork_with_worktree(), None, true)));
}

/// Nothing carries on in the fork what the agent is doing in its source.
#[tokio::test]
async fn the_whole_conversation_is_copied_and_what_is_going_ends_there() {
    let [first_prompt, first_reply, second_prompt, second_reply] = conversation().try_into().unwrap();
    let interrupted = AgentRun {
        state: AgentRunState::Ended(AgentRunEnd::Interrupted),
        updated_at: LATER,
        ..second_run()
    };
    let cut_call = ToolCall {
        output: Some("Interrupted: the session was forked before this call finished.".into()),
        status: ToolCallStatus::Error,
        finished_at: Some(LATER),
        ..open_call()
    };
    let mut mocks = Mocks::with_source(source());
    mocks.expect_saved(&fork());
    mocks.expect_prompt_copied(&first_prompt, first_run(), 0x1001);
    mocks.expect_reply_copied(&first_reply, 0x1003);
    mocks.expect_prompt_copied(&second_prompt, interrupted, 0x1004);
    mocks.expect_reply_copied(&second_reply, 0x1006);
    mocks.expect_calls_copied(vec![(call("t1", FIRST_RUN), 0x1002), (cut_call, 0x1005)], 0x1007);
    mocks.expect_file_copied(FIRST_FILE);
    mocks.expect_file_copied(SECOND_FILE);
    mocks.expect_checkpoint_saved(Ok(()));
    mocks.expect_worktree(Some(&base_of(&fork_checkpoint())), Some("/wt/fork"));
    mocks.expect_files_restored(fork_checkpoint(), Ok(true));
    mocks.expect_announced(&fork_with_worktree());

    let forked = mocks.fork(None).await;

    assert_eq!(forked.map(|(fork, _, _)| fork.id), Ok(FORK));
}

#[tokio::test]
async fn forking_from_a_prompt_keeps_what_came_before_and_hands_back_the_prompt() {
    let checkpoint = format!("{SOURCE}/{SECOND_PROMPT}");
    let mut mocks = Mocks::with_source(source());
    mocks.expect_saved(&fork());
    mocks.expect_prompt_copied(&conversation()[0], first_run(), 0x1001);
    mocks.expect_reply_copied(&conversation()[1], 0x1003);
    mocks.expect_calls_copied(vec![(call("t1", FIRST_RUN), 0x1002)], 0x1004);
    mocks.expect_file_copied(FIRST_FILE);
    mocks.expect_checkpoint_of(SECOND_PROMPT, Ok(true));
    mocks.expect_worktree(Some(&base_of(&checkpoint)), Some("/wt/fork"));
    mocks.expect_files_restored(checkpoint, Ok(true));
    mocks.expect_announced(&fork_with_worktree());

    let forked = mocks.fork(Some(SECOND_PROMPT)).await;

    let text = "Now add tests".to_string();
    assert_eq!(forked, Ok((fork_with_worktree(), Some(text), true)));
}

#[tokio::test]
async fn a_fork_from_the_first_prompt_has_no_conversation() {
    let checkpoint = format!("{SOURCE}/{FIRST_PROMPT}");
    let mut mocks = Mocks::with_source(source());
    mocks.expect_saved(&fork());
    mocks.expect_calls_copied(vec![], 0x1001);
    mocks.expect_checkpoint_of(FIRST_PROMPT, Ok(true));
    mocks.expect_worktree(Some(&base_of(&checkpoint)), Some("/wt/fork"));
    mocks.expect_files_restored(checkpoint, Ok(true));
    mocks.expect_announced(&fork_with_worktree());

    let forked = mocks.fork(Some(FIRST_PROMPT)).await;

    let text = "Add a cache".to_string();
    assert_eq!(forked, Ok((fork_with_worktree(), Some(text), true)));
}

/// History from before checkpoints, or git failing to make one.
#[tokio::test]
async fn without_a_checkpoint_it_starts_from_the_branch_of_its_source() {
    let stopped = || GitError::command_failed("it stopped");
    let mut whole = Mocks::with_source(source());
    whole.expect_checkpoint_saved(Err(stopped()));
    let mut from_old_prompt = Mocks::with_source(source());
    from_old_prompt.expect_checkpoint_of(SECOND_PROMPT, Ok(false));
    let mut from_prompt = Mocks::with_source(source());
    from_prompt.expect_checkpoint_of(SECOND_PROMPT, Err(stopped()));

    for (case, mut mocks, message_id) in [
        ("not made", whole, None),
        ("not found", from_old_prompt, Some(SECOND_PROMPT)),
        ("can't be looked for", from_prompt, Some(SECOND_PROMPT)),
    ] {
        mocks.expect_saved(&fork());
        mocks.allow_copies();
        mocks.expect_worktree(Some("agent/cache"), Some("/wt/fork"));
        mocks.expect_announced(&fork_with_worktree());

        let (session, _, files_copied) = mocks.fork(message_id).await.expect(case);

        assert_eq!(session, fork_with_worktree(), "{case}");
        assert!(!files_copied, "{case}");
    }
}

/// Outside git, or with worktrees off: both work in the folder of the project, and restoring
/// a checkpoint there would undo the user's changes.
#[tokio::test]
async fn without_a_worktree_only_the_conversation_is_copied() {
    let mut mocks = Mocks::with_source(source());
    mocks.expect_saved(&fork());
    mocks.allow_copies();
    mocks.expect_checkpoint_saved(Ok(()));
    mocks.expect_worktree(Some(&base_of(&fork_checkpoint())), None);
    mocks.expect_announced(&fork());

    let forked = mocks.fork(None).await;

    assert_eq!(forked, Ok((fork(), None, false)));
}

#[tokio::test]
async fn it_can_only_be_forked_from_one_of_its_prompts() {
    let elsewhere = MessageId(Uuid::nil());
    for (case, id) in [("a reply", FIRST_REPLY), ("of another session", elsewhere)] {
        let mocks = Mocks::with_source(source());

        let error = mocks.fork(Some(id)).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{case}");
        assert!(error.message.contains("not a prompt of this session"), "{error}");
    }
}

/// What the user is told is why it stopped, even if the clean-up fails too.
#[tokio::test]
async fn a_fork_whose_conversation_is_not_copied_whole_is_undone() {
    let locked = DomainError::new(ErrorKind::Conflict, "locked");
    for purged in [Ok(()), Err(locked)] {
        let mut mocks = Mocks::with_source(source());
        mocks.expect_saved(&fork());
        mocks.attachments.expect_copy().returning(|_, _, _| Ok(()));
        mocks.runs.expect_create().times(1).returning(|_, _| Ok(()));
        mocks
            .messages
            .expect_create()
            .times(1)
            .returning(|_| Err(StorageError::unavailable("disk full")));
        mocks.expect_purged(fork(), purged.clone());

        let error = mocks.fork(None).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::Unavailable, "{purged:?}");
        assert!(error.message.contains("disk full"), "{error}");
    }
}

#[tokio::test]
async fn a_fork_whose_files_are_not_restored_is_undone_with_its_worktree() {
    let mut mocks = Mocks::with_source(source());
    mocks.expect_saved(&fork());
    mocks.allow_copies();
    mocks.expect_checkpoint_saved(Ok(()));
    mocks.expect_worktree(Some(&base_of(&fork_checkpoint())), Some("/wt/fork"));
    mocks.expect_files_restored(fork_checkpoint(), Err(GitError::command_failed("disk full")));
    mocks.expect_purged(fork_with_worktree(), Ok(()));

    let error = mocks.fork(None).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("disk full"), "{error}");
}
