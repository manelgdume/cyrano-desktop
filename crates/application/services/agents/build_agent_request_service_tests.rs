use super::*;
use crate::response::{
    ListToolSpecsServiceResponse, LoadPromptAttachmentsServiceResponse,
    ReadProjectInstructionsServiceResponse,
};
use crate::services::{
    MockListToolSpecsService, MockLoadPromptAttachmentsService, MockReadProjectInstructionsService,
};
use cyrano_domain::entities::{
    Attachment, AttachmentId, InstructionsFile, LlmRequest, MessageId, PluginId, Project, ProjectId,
    Settings, Skill,
};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::ports::MockListSkills;
use cyrano_domain::repositories::{MockMessageRepository, MockSettingsRepository};
use cyrano_domain::value_objects::{AgentMode, AttachmentFormat, Block, PromptPart, Role, SkillUse};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));
const OPUS: &str = "anthropic/claude-opus-5-5";
/// It has no options to choose.
const LLAMA: &str = "ollama/llama";

#[derive(Default)]
struct Mocks {
    settings: MockSettingsRepository,
    messages: MockMessageRepository,
    tool_specs: MockListToolSpecsService,
    load_attachments: MockLoadPromptAttachmentsService,
    instructions: MockReadProjectInstructionsService,
    skills: MockListSkills,
}

impl Mocks {
    /// With these settings and conversation, one skill, one tool, one file and an `AGENTS.md`.
    fn with(settings: Settings, history: Vec<Message>) -> Self {
        let mut mocks = Self::default();
        mocks.settings.expect_get().times(1).return_once(|| Ok(settings));
        mocks
            .messages
            .expect_list_by_session()
            .with(eq(SESSION))
            .times(1)
            .return_once(|_| Ok(history));
        mocks.skills.expect_execute().returning(|| vec![skill()]);
        mocks
            .instructions
            .expect_execute()
            .withf(|request| request.workdir == "/wt/a")
            .returning(|_| ReadProjectInstructionsServiceResponse {
                files: vec![InstructionsFile {
                    name: "AGENTS.md".into(),
                    content: "Use pnpm.".into(),
                }],
            });
        mocks
            .tool_specs
            .expect_execute()
            .returning(|_| ListToolSpecsServiceResponse { specs: vec![tool()] });
        mocks.load_attachments.expect_execute().returning(|_| {
            Ok(LoadPromptAttachmentsServiceResponse {
                attachments: attachments(),
            })
        });
        mocks
    }

    /// The request for the next reply of this model, in `/wt/a`.
    async fn build(self, session: &Session, model: &str) -> Result<LlmRequest, DomainError> {
        let service = BuildAgentRequestService::new(BuildAgentRequestServiceDeps {
            settings: Arc::new(self.settings),
            messages: Arc::new(self.messages),
            tool_specs: Arc::new(self.tool_specs),
            load_attachments: Arc::new(self.load_attachments),
            instructions: Arc::new(self.instructions),
            skills: Arc::new(self.skills),
        });
        let request = BuildAgentRequestServiceRequest {
            session,
            project: &Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap(),
            workdir: "/wt/a",
            model: &ModelRef::parse(model).unwrap(),
        };
        Ok(service.execute(request).await?.request)
    }
}

fn session() -> Session {
    Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH)
}

fn message(role: Role, block: Block) -> Message {
    Message {
        id: MessageId(Uuid::nil()),
        session_id: SESSION,
        role,
        blocks: vec![block],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

fn prompt() -> Message {
    message(Role::User, Block::Text { text: "Hi".into() })
}

/// A reply that calls a tool.
fn tool_use() -> Message {
    let call = Block::ToolUse {
        id: "1".into(),
        name: "bash".into(),
        input: json!({}),
    };
    message(Role::Assistant, call)
}

fn skill() -> Skill {
    Skill {
        id: PluginId(Uuid::nil()),
        name: "Tests".into(),
        description: String::new(),
        content: "Always test.".into(),
        applies: SkillUse::Always,
        files: vec![],
    }
}

fn tool() -> ToolSpec {
    ToolSpec {
        name: "bash".into(),
        description: "Runs a command".into(),
        input_schema: json!({"type": "object"}),
    }
}

fn attachments() -> PromptAttachments {
    let attachment = Attachment {
        id: AttachmentId(Uuid::from_u128(3)),
        name: "a.png".into(),
        format: AttachmentFormat::Png,
        size: 1,
    };
    let part = PromptPart::Image {
        attachment: attachment.clone(),
        data: vec![1],
    };
    PromptAttachments([(attachment.id, part)].into())
}

/// The user has a prompt of their own for plan mode.
fn settings() -> Settings {
    let mut settings = Settings {
        effort: Effort::Medium,
        ..Settings::default()
    };
    settings.agent_modes.plan.prompt = Some("Plan {{project}} on {{branch}} in {{workdir}}.".into());
    settings
}

#[tokio::test]
async fn it_has_all_that_the_model_needs_for_its_next_reply() {
    let planning = Session {
        agent_mode: AgentMode::Plan,
        branch: Some("agent/fix".into()),
        ..session()
    };
    let model = ModelRef::parse(OPUS).unwrap();
    let mut mocks = Mocks::with(settings(), vec![prompt()]);
    mocks.tool_specs = MockListToolSpecsService::default();
    mocks
        .tool_specs
        .expect_execute()
        .withf(|request| request.agent_mode == AgentMode::Plan)
        .times(1)
        .returning(|_| ListToolSpecsServiceResponse { specs: vec![tool()] });

    let request = mocks.build(&planning, OPUS).await;

    let mut request = request.unwrap();
    let project_says = request
        .system
        .split_off(request.system.find("\n\n## Project").unwrap());
    assert!(project_says.contains("Use pnpm."), "{project_says}");
    let expected = LlmRequest {
        model,
        system: "Plan app on agent/fix in /wt/a.\n\n## Skill: Tests\nAlways test.".into(),
        messages: vec![prompt()],
        attachments: attachments(),
        tools: vec![tool()],
        max_tokens: 64_000,
        effort: Effort::Medium,
        fast: false,
        compact_at: None,
    };
    assert_eq!(request, expected);
}

#[tokio::test]
async fn a_mode_without_a_prompt_of_the_user_has_the_default() {
    let mocks = Mocks::with(settings(), vec![prompt()]);

    let system = mocks.build(&session(), OPUS).await.unwrap().system;

    assert!(system.contains("## Mode: Agent"), "{system}");
    assert!(!system.contains("Plan app"), "{system}");
}

#[tokio::test]
async fn the_sessions_effort_wins_and_goes_no_further_than_the_model() {
    for (model, effort, expected) in [
        (OPUS, None, Effort::Medium),
        (OPUS, Some(Effort::Max), Effort::Max),
        (OPUS, Some(Effort::Off), Effort::Low),
        ("anthropic/claude-opus-4-6", Some(Effort::XHigh), Effort::High),
    ] {
        let mocks = Mocks::with(settings(), vec![prompt()]);
        let session = Session { effort, ..session() };

        let request = mocks.build(&session, model).await.unwrap();

        assert_eq!(request.effort, expected, "{model}, {effort:?}");
    }
}

/// The session may have been on another model when they were chosen.
#[tokio::test]
async fn only_the_options_the_model_has_are_sent() {
    for (model, compact_at, fast, expected) in [
        (OPUS, Some(200_000), true, (true, Some(200_000))),
        (OPUS, Some(150_000), false, (false, None)),
        (OPUS, None, true, (true, None)),
        (LLAMA, Some(200_000), true, (false, None)),
    ] {
        let mocks = Mocks::with(settings(), vec![prompt()]);
        let session = Session {
            fast,
            compact_at,
            ..session()
        };

        let request = mocks.build(&session, model).await.unwrap();

        let found = (request.fast, request.compact_at);
        assert_eq!(found, expected, "{model}, {compact_at:?}");
    }
}

/// Providers refuse a conversation with a call that has no result.
#[tokio::test]
async fn a_call_cut_short_is_answered_for_the_provider() {
    let mut mocks = Mocks::with(settings(), vec![prompt(), tool_use()]);
    mocks.load_attachments = MockLoadPromptAttachmentsService::default();
    mocks
        .load_attachments
        .expect_execute()
        .withf(|request| request.history.len() == 3 && request.model.key() == OPUS)
        .times(1)
        .returning(|_| {
            Ok(LoadPromptAttachmentsServiceResponse {
                attachments: attachments(),
            })
        });

    let messages = mocks.build(&session(), OPUS).await.unwrap().messages;

    assert_eq!(messages[..2], [prompt(), tool_use()]);
    assert!(messages[2].is_tool_result(), "{messages:?}");
}

#[tokio::test]
async fn files_that_can_not_be_read_are_an_error() {
    let mut mocks = Mocks::with(settings(), vec![prompt()]);
    mocks.load_attachments = MockLoadPromptAttachmentsService::default();
    mocks
        .load_attachments
        .expect_execute()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full").into()));

    let error = mocks.build(&session(), OPUS).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
