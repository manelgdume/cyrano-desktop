use crate::request::{
    ForkSessionUseCaseRequest, GetProjectServiceRequest, GetSessionServiceRequest,
    PrepareWorktreeServiceRequest, PurgeSessionServiceRequest,
};
use crate::response::ForkSessionUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetProjectService, GetSessionService, PrepareWorktreeService, PurgeSessionService};
use cyrano_domain::entities::{
    AgentRun, AgentRunId, Message, MessageId, Project, Session, SessionId, ToolCall, ToolCallId,
};
use cyrano_domain::ports::{
    CurrentTime, DeleteCheckpoints, DeleteCheckpointsInput, EmitEvent, GenerateId, HasCheckpoint,
    HasCheckpointInput, RestoreCheckpoint, RestoreCheckpointInput, SaveCheckpoint, SaveCheckpointInput,
};
use cyrano_domain::repositories::{
    AgentRunRepository, AttachmentRepository, MessageRepository, SessionRepository, ToolCallRepository,
};
use cyrano_domain::request::BuildBranchNameServiceRequest;
use cyrano_domain::services::BuildBranchNameService;
use cyrano_domain::value_objects::{AgentRunEnd, CheckpointName, DomainEvent};
use cyrano_shared::errors::{DomainError, OrLog};
use std::collections::HashMap;
use std::sync::Arc;

/// What [`ForkSessionUseCase`] needs.
pub struct ForkSessionUseCaseDeps {
    pub get_session: Arc<GetSessionService>,
    pub sessions: Arc<dyn SessionRepository>,
    pub get_project: Arc<GetProjectService>,
    pub messages: Arc<dyn MessageRepository>,
    pub attachments: Arc<dyn AttachmentRepository>,
    pub runs: Arc<dyn AgentRunRepository>,
    pub tool_calls: Arc<dyn ToolCallRepository>,
    pub worktrees: Arc<PrepareWorktreeService>,
    /// Undoes a fork that could not be finished.
    pub purge: Arc<PurgeSessionService>,
    pub save_checkpoint: Arc<dyn SaveCheckpoint>,
    pub has_checkpoint: Arc<dyn HasCheckpoint>,
    pub restore_checkpoint: Arc<dyn RestoreCheckpoint>,
    pub delete_checkpoints: Arc<dyn DeleteCheckpoints>,
    pub events: Arc<dyn EmitEvent>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
}

/// Starts a new agent session from another one: the same conversation (all of it, or up to
/// a prompt) and the same files, on a branch and worktree of its own, so both can go on
/// separately. The source is left as it is; what its agent is doing now is not carried on.
pub struct ForkSessionUseCase {
    deps: ForkSessionUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ForkSessionUseCase {
    pub fn new(deps: ForkSessionUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ForkSessionUseCaseRequest,
    ) -> Result<ForkSessionUseCaseResponse, DomainError> {
        let ForkSessionUseCaseRequest {
            session_id,
            message_id,
        } = request;
        let source = self
            .deps
            .get_session
            .execute(GetSessionServiceRequest { id: session_id })
            .await?
            .session;
        let history = self.deps.messages.list_by_session(session_id).await?;
        let (kept, prompt) = Self::cut_history(&history, message_id)?;
        let project = self
            .deps
            .get_project
            .execute(GetProjectServiceRequest {
                id: source.project_id,
            })
            .await?
            .project;
        let mut fork = self.new_session(&source);
        self.deps.sessions.create(&fork).await?;
        let copied = self
            .copy_work(&source, &mut fork, kept, &project, message_id)
            .await;
        let files_copied = match copied {
            Ok(files_copied) => files_copied,
            Err(error) => {
                self.discard(&fork).await;
                return Err(error);
            }
        };
        self.deps
            .events
            .execute(DomainEvent::SessionUpdated(fork.clone()));
        Ok(ForkSessionUseCaseResponse {
            session: fork,
            prompt,
            files_copied,
        })
    }
}

impl ForkSessionUseCase {
    /// The messages the fork keeps, and the prompt it was made before (if any).
    fn cut_history(
        history: &[Message],
        at: Option<MessageId>,
    ) -> Result<(&[Message], Option<String>), DomainError> {
        let Some(id) = at else {
            return Ok((history, None));
        };
        let index = Message::find_prompt(history, id)?;
        Ok((&history[..index], Some(history[index].text())))
    }

    /// Same project, model and modes as the source, on a branch of its own.
    fn new_session(&self, source: &Session) -> Session {
        let id = SessionId(self.deps.ids.execute());
        let title = format!("{} (fork)", source.title);
        let now = self.deps.clock.execute();
        Session {
            branch: Some(Self::branch_for(id, &title)),
            title,
            base_branch: source.base_branch.clone(),
            agent_mode: source.agent_mode,
            model: source.model.clone(),
            effort: source.effort,
            fast: source.fast,
            compact_at: source.compact_at,
            ..Session::new(id, source.project_id, now)
        }
    }

    /// `agent/<title>-<8 random hex>`, unique even when the same session is forked twice.
    fn branch_for(id: SessionId, title: &str) -> String {
        let simple = id.as_uuid().simple().to_string();
        let base = BuildBranchNameService::new()
            .execute(BuildBranchNameServiceRequest { title })
            .branch;
        format!("{base}-{}", &simple[simple.len() - 8..])
    }

    /// The conversation and then the files. Tells whether there were files to copy.
    async fn copy_work(
        &self,
        source: &Session,
        fork: &mut Session,
        kept: &[Message],
        project: &Project,
        at: Option<MessageId>,
    ) -> Result<bool, DomainError> {
        self.copy_history(source, fork, kept).await?;
        self.copy_files(source, fork, project, at).await
    }

    /// Leaves nothing of a fork that failed half way. The failure that matters is the one that
    /// stopped it, so one here is not reported.
    async fn discard(&self, fork: &Session) {
        self.deps
            .purge
            .execute(PurgeSessionServiceRequest { session: fork })
            .await
            .or_log("discard a fork that failed half way");
    }

    /// The kept messages and their tool calls, under new ids, and the files in them.
    async fn copy_history(
        &self,
        source: &Session,
        fork: &Session,
        kept: &[Message],
    ) -> Result<(), DomainError> {
        for attachment in kept.iter().flat_map(Message::attachments) {
            self.deps
                .attachments
                .copy(attachment.id, source.id, fork.id)
                .await?;
        }
        let runs = self.deps.runs.list_by_session(source.id).await?;
        let mut run_ids = HashMap::new();
        for message in kept {
            let copy = Message {
                id: MessageId(self.deps.ids.execute()),
                session_id: fork.id,
                ..message.clone()
            };
            match runs.iter().find(|run| run.prompt_id == message.id) {
                Some(run) => {
                    let run_copy = self.copy_run(run, &copy)?;
                    self.deps.runs.create(&run_copy, &copy).await?;
                    run_ids.insert(run.id, run_copy.id);
                }
                None => self.deps.messages.create(&copy).await?,
            }
        }
        self.copy_tool_calls(source, fork, &run_ids).await
    }

    /// The same run in the fork, where `prompt` is the copy of its prompt. One that is still
    /// going in the source ends here: nothing carries it on.
    fn copy_run(&self, run: &AgentRun, prompt: &Message) -> Result<AgentRun, DomainError> {
        let mut copy = AgentRun {
            id: AgentRunId(self.deps.ids.execute()),
            session_id: prompt.session_id,
            prompt_id: prompt.id,
            ..run.clone()
        };
        if copy.is_active() {
            copy.end(AgentRunEnd::Interrupted, self.deps.clock.execute())?;
        }
        Ok(copy)
    }

    /// The calls of the copied runs, which are now those of `run_ids`.
    async fn copy_tool_calls(
        &self,
        source: &Session,
        fork: &Session,
        run_ids: &HashMap<AgentRunId, AgentRunId>,
    ) -> Result<(), DomainError> {
        for call in self.deps.tool_calls.list_by_session(source.id).await? {
            let Some(run_id) = run_ids.get(&call.run_id) else {
                continue;
            };
            let mut copy = ToolCall {
                id: ToolCallId(self.deps.ids.execute()),
                session_id: fork.id,
                run_id: *run_id,
                ..call
            };
            copy.interrupt(
                "Interrupted: the session was forked before this call finished.",
                self.deps.clock.execute(),
            );
            self.deps.tool_calls.save(&copy).await?;
        }
        Ok(())
    }

    /// Gives the fork its worktree, starting where the source's files were at the fork point,
    /// and puts those files in it. `false` when there was nothing to copy them from or into.
    async fn copy_files(
        &self,
        source: &Session,
        fork: &mut Session,
        project: &Project,
        at: Option<MessageId>,
    ) -> Result<bool, DomainError> {
        let checkpoint = self.checkpoint(source, fork.id, project, at).await;
        let copied = self
            .copy_checkpoint(source, fork, project, checkpoint.as_ref())
            .await;
        if let (None, Some(made)) = (at, &checkpoint) {
            // Made only for this copy. One that stays goes with the source.
            self.deps
                .delete_checkpoints
                .execute(DeleteCheckpointsInput {
                    dir: source.workdir(project),
                    prefix: made.as_str(),
                })
                .await
                .or_log("delete the checkpoint made for a fork");
        }
        copied
    }

    async fn copy_checkpoint(
        &self,
        source: &Session,
        fork: &mut Session,
        project: &Project,
        checkpoint: Option<&CheckpointName>,
    ) -> Result<bool, DomainError> {
        // Without a checkpoint the fork starts from the source branch's last commit.
        let start = checkpoint
            .map(CheckpointName::base_revision)
            .or_else(|| source.branch.clone());
        *fork = self
            .deps
            .worktrees
            .execute(PrepareWorktreeServiceRequest {
                session: fork.clone(),
                project,
                start: start.as_deref(),
            })
            .await?
            .session;
        let (Some(dir), Some(name)) = (fork.worktree_path.as_deref(), checkpoint) else {
            return Ok(false);
        };
        Ok(self
            .deps
            .restore_checkpoint
            .execute(RestoreCheckpointInput {
                dir,
                name: name.as_str(),
            })
            .await?)
    }

    /// The source's files at the fork point: the checkpoint saved before the prompt, or one
    /// saved now for a whole-session fork. `None` outside git or for history from before
    /// checkpoints.
    async fn checkpoint(
        &self,
        source: &Session,
        fork: SessionId,
        project: &Project,
        at: Option<MessageId>,
    ) -> Option<CheckpointName> {
        let dir = source.workdir(project);
        match at {
            Some(message) => {
                let name = CheckpointName::before_message(source.id, message);
                let found = self
                    .deps
                    .has_checkpoint
                    .execute(HasCheckpointInput {
                        dir,
                        name: name.as_str(),
                    })
                    .await;
                matches!(found, Ok(true)).then_some(name)
            }
            None => {
                let name = CheckpointName::for_fork(source.id, fork);
                let saved = self
                    .deps
                    .save_checkpoint
                    .execute(SaveCheckpointInput {
                        dir,
                        name: name.as_str(),
                    })
                    .await;
                saved.is_ok().then_some(name)
            }
        }
    }
}

#[cfg(test)]
#[path = "fork_session_use_case_tests.rs"]
mod tests;
