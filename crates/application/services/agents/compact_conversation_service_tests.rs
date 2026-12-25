use super::*;
use crate::response::StreamAgentTurnServiceResponse;
use crate::services::MockStreamAgentTurnService;
use cyrano_domain::entities::{AgentRunId, ProjectId, Session, SessionId};
use cyrano_domain::ports::{MockCurrentTime, MockEmitEvent, MockGenerateId};
use cyrano_domain::repositories::MockMessageRepository;
use cyrano_domain::value_objects::{StopReason, Usage};
use mockall::predicate::eq;
use mockall::Sequence;
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const RUN: AgentRunId = AgentRunId(Uuid::from_u128(2));

fn model() -> ModelRef {
    ModelRef::new("xai", "grok-4.6")
}

fn session() -> Session {
    Session::new(SESSION, ProjectId(Uuid::nil()), OffsetDateTime::UNIX_EPOCH)
}

fn turn(text: &str) -> LlmTurn {
    LlmTurn {
        blocks: vec![Block::Text { text: text.into() }],
        stop: StopReason::EndTurn,
        usage: Usage::default(),
        calls: vec![],
        served_by: None,
        provider_state: None,
    }
}

fn message(role: Role, block: Block) -> Message {
    Message {
        id: MessageId(Uuid::from_u128(3)),
        session_id: SESSION,
        role,
        blocks: vec![block],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

/// How it is stored.
fn compaction(summary: &str) -> Message {
    let summary = summary.into();
    Message {
        model: Some(model()),
        ..message(Role::Assistant, Block::Compaction { summary })
    }
}

/// A model that gives these answers, in order, to a conversation with this prompt.
struct Compacting {
    prompt: String,
    window: Option<u64>,
    answers: Vec<ModelAnswer>,
    /// The message that is stored.
    saved: Option<Message>,
}

impl Compacting {
    /// How it ended, and how long the transcripts that the model got were.
    async fn run(self) -> (Result<CompactionEnd, DomainError>, Vec<usize>) {
        let mut messages = MockMessageRepository::default();
        let text = Block::Text { text: self.prompt };
        messages
            .expect_list_by_session()
            .with(eq(SESSION))
            .times(1)
            .return_once(|_| Ok(vec![message(Role::User, text)]));
        let events = Self::events(self.saved.as_ref());
        if let Some(saved) = self.saved {
            messages
                .expect_create()
                .with(eq(saved))
                .times(1)
                .returning(|_| Ok(()));
        }
        let (stream_turn, lengths) = Self::model(self.answers);
        let mut ids = MockGenerateId::default();
        ids.expect_execute().return_const(Uuid::from_u128(3));
        let mut clock = MockCurrentTime::default();
        clock.expect_execute().return_const(OffsetDateTime::UNIX_EPOCH);
        let service = CompactConversationService::new(CompactConversationServiceDeps {
            messages: Arc::new(messages),
            stream_turn: Arc::new(stream_turn),
            events: Arc::new(events),
            ids: Arc::new(ids),
            clock: Arc::new(clock),
        });
        let request = CompactConversationServiceRequest {
            run_id: RUN,
            session: &session(),
            model: &model(),
            window: self.window,
        };
        let end = service.execute(request).await.map(|response| response.end);
        let lengths = std::mem::take(&mut *lengths.lock().unwrap());
        (end, lengths)
    }

    /// What is told: that it is at it, and then the summary.
    fn events(saved: Option<&Message>) -> MockEmitEvent {
        let mut events = MockEmitEvent::default();
        let mut order = Sequence::new();
        let started = DomainEvent::AgentActivityChanged {
            session_id: SESSION,
            activity: AgentActivity::Compacting,
        };
        for event in std::iter::once(started).chain(saved.cloned().map(DomainEvent::MessageAdded)) {
            events
                .expect_execute()
                .with(eq(event))
                .times(1)
                .in_sequence(&mut order)
                .return_const(());
        }
        events
    }

    fn model(answers: Vec<ModelAnswer>) -> (MockStreamAgentTurnService, Arc<std::sync::Mutex<Vec<usize>>>) {
        let lengths = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut order = Sequence::new();
        let mut stream_turn = MockStreamAgentTurnService::default();
        for answer in answers {
            let lengths = lengths.clone();
            stream_turn
                .expect_execute()
                .withf(|request| {
                    (request.session_id, request.run_id, request.reply_use)
                        == (SESSION, RUN, ReplyUse::Summary)
                        && request.request.tools.is_empty()
                })
                .times(1)
                .in_sequence(&mut order)
                .return_once(move |request| {
                    lengths
                        .lock()
                        .unwrap()
                        .push(request.request.messages[0].text().len());
                    Ok(StreamAgentTurnServiceResponse { answer })
                });
        }
        (stream_turn, lengths)
    }
}

#[tokio::test]
async fn the_summary_of_the_model_goes_to_the_conversation() {
    let compacting = Compacting {
        prompt: "Fix the login".into(),
        window: Some(100_000),
        answers: vec![ModelAnswer::Turn(AgentTurn::Finished(turn(
            " The login is half done.\n",
        )))],
        saved: Some(compaction("The login is half done.")),
    };

    let (end, _) = compacting.run().await;

    assert_eq!(end, Ok(CompactionEnd::Compacted));
}

#[tokio::test]
async fn a_stop_leaves_the_conversation_as_it_was() {
    let compacting = Compacting {
        prompt: "Fix the login".into(),
        window: None,
        answers: vec![ModelAnswer::Turn(AgentTurn::Stopped(vec![]))],
        saved: None,
    };

    let (end, _) = compacting.run().await;

    assert_eq!(end, Ok(CompactionEnd::Stopped));
}

#[tokio::test]
async fn an_empty_summary_does_not_take_the_place_of_the_conversation() {
    let compacting = Compacting {
        prompt: "Fix the login".into(),
        window: None,
        answers: vec![ModelAnswer::Turn(AgentTurn::Finished(turn(" ")))],
        saved: None,
    };

    let (end, _) = compacting.run().await;

    assert!(end.unwrap_err().message.contains("no summary"));
}

/// The window may be smaller than the provider says.
#[tokio::test]
async fn a_transcript_that_does_not_fit_is_cut_and_sent_again() {
    let too_long = ModelAnswer::ContextExceeded("too long".into());
    let compacting = Compacting {
        prompt: "x".repeat(30_000),
        window: Some(10_000),
        answers: vec![too_long; 3],
        saved: None,
    };

    let (end, lengths) = compacting.run().await;

    assert!(end.unwrap_err().message.contains("too long"));
    let rounded: Vec<usize> = lengths.iter().map(|length| length / 1_000).collect();
    assert_eq!(rounded, [20, 10, 5]);
}
