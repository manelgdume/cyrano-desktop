use super::*;
use crate::response::{
    BuildAgentRequestServiceResponse, CompactConversationServiceResponse, ListAllModelsServiceResponse,
    StreamAgentTurnServiceResponse,
};
use crate::services::{
    MockBuildAgentRequestService, MockCompactConversationService, MockListAllModelsService,
    MockStreamAgentTurnService,
};
use cyrano_domain::entities::{
    LlmTurn, Message, MessageId, ModelInfo, Project, ProjectId, PromptAttachments, Session, SessionId,
};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::value_objects::{Block, Effort, ModelOptions, Role, StopReason, Usage};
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

/// A conversation of this many tokens.
fn llm_request(tokens: usize) -> LlmRequest {
    let prompt = Message {
        id: MessageId(Uuid::nil()),
        session_id: SESSION,
        role: Role::User,
        blocks: vec![Block::Text {
            text: "word".repeat(tokens),
        }],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    };
    LlmRequest {
        model: model(),
        system: String::new(),
        messages: vec![prompt],
        attachments: PromptAttachments::default(),
        tools: vec![],
        max_tokens: 1,
        effort: Effort::High,
        fast: false,
        compact_at: None,
    }
}

fn done() -> ModelAnswer {
    ModelAnswer::Turn(AgentTurn::Finished(turn("Done.")))
}

fn too_long() -> ModelAnswer {
    ModelAnswer::ContextExceeded("too long".into())
}

/// What happens when a model with a window of 10,000 tokens is asked.
struct Asking {
    models: MockListAllModelsService,
    /// Tokens of the conversation each time it is read.
    conversations: Vec<usize>,
    compaction: Option<CompactionEnd>,
    answers: Vec<ModelAnswer>,
}

impl Asking {
    fn new(conversations: Vec<usize>, compaction: Option<CompactionEnd>, answers: Vec<ModelAnswer>) -> Self {
        let mut models = MockListAllModelsService::default();
        models.expect_execute().returning(|| {
            let listed = ModelInfo {
                model: model(),
                label: "Grok".into(),
                context_window: 10_000,
                local: false,
                options: ModelOptions::default(),
                inputs: None,
            };
            Ok(ListAllModelsServiceResponse { models: vec![listed] })
        });
        Self {
            models,
            conversations,
            compaction,
            answers,
        }
    }

    /// Gives these answers, in order.
    fn model(answers: Vec<ModelAnswer>) -> MockStreamAgentTurnService {
        let mut order = Sequence::new();
        let mut stream_turn = MockStreamAgentTurnService::default();
        for answer in answers {
            stream_turn
                .expect_execute()
                .withf(|request| {
                    (request.session_id, request.run_id, request.reply_use)
                        == (SESSION, RUN, ReplyUse::Conversation)
                })
                .times(1)
                .in_sequence(&mut order)
                .return_once(|_| Ok(StreamAgentTurnServiceResponse { answer }));
        }
        stream_turn
    }

    async fn run(self) -> Result<AgentTurn, DomainError> {
        let mut order = Sequence::new();
        let mut build_request = MockBuildAgentRequestService::default();
        for tokens in self.conversations {
            build_request
                .expect_execute()
                .times(1)
                .in_sequence(&mut order)
                .returning(move |_| {
                    let request = llm_request(tokens);
                    Ok(BuildAgentRequestServiceResponse { request })
                });
        }
        let mut compact = MockCompactConversationService::default();
        if let Some(end) = self.compaction {
            compact
                .expect_execute()
                .withf(|request| request.run_id == RUN && request.session.id == SESSION)
                .times(1)
                .returning(move |_| Ok(CompactConversationServiceResponse { end }));
        }
        let service = AskAgentModelService::new(AskAgentModelServiceDeps {
            models: Arc::new(self.models),
            build_request: Arc::new(build_request),
            stream_turn: Arc::new(Self::model(self.answers)),
            compact: Arc::new(compact),
        });
        let request = AskAgentModelServiceRequest {
            run_id: RUN,
            conversation: BuildAgentRequestServiceRequest {
                session: &session(),
                project: &Project::new(ProjectId(Uuid::nil()), "app", "/app", OffsetDateTime::UNIX_EPOCH)
                    .unwrap(),
                workdir: "/app",
                model: &model(),
            },
        };
        service.execute(request).await.map(|response| response.turn)
    }
}

#[tokio::test]
async fn a_conversation_that_fits_is_asked_as_it_is() {
    let turn = Asking::new(vec![100], None, vec![done()]).run().await;

    assert_eq!(turn, Ok(AgentTurn::Finished(self::turn("Done."))));
}

#[tokio::test]
async fn one_that_fills_the_window_is_compacted_before_or_when_the_provider_says_so() {
    let compacted = Some(CompactionEnd::Compacted);
    for (case, conversations, answers) in [
        ("before", vec![9_000, 100], vec![done()]),
        ("the provider says so", vec![100, 50], vec![too_long(), done()]),
    ] {
        let turn = Asking::new(conversations, compacted, answers).run().await;

        assert_eq!(turn, Ok(AgentTurn::Finished(self::turn("Done."))), "{case}");
    }
}

#[tokio::test]
async fn one_that_does_not_fit_even_then_is_an_error() {
    let compacted = Some(CompactionEnd::Compacted);
    let asking = Asking::new(vec![100, 50], compacted, vec![too_long(), too_long()]);

    let error = asking.run().await.unwrap_err();

    assert!(error.message.contains("too long"), "{error}");
}

#[tokio::test]
async fn a_stop_while_it_is_compacted_stops_the_agent() {
    let turn = Asking::new(vec![9_000], Some(CompactionEnd::Stopped), vec![])
        .run()
        .await;

    assert_eq!(turn, Ok(AgentTurn::Stopped(vec![])));
}

#[tokio::test]
async fn without_the_list_of_models_the_provider_is_asked() {
    let mut asking = Asking::new(vec![9_000], None, vec![done()]);
    asking.models = MockListAllModelsService::default();
    asking
        .models
        .expect_execute()
        .times(1)
        .returning(|| Err(StorageError::unavailable("disk full").into()));

    assert!(asking.run().await.is_ok());
}
