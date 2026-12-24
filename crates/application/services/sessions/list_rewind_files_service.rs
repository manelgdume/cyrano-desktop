use crate::request::ListRewindFilesServiceRequest;
use crate::response::ListRewindFilesServiceResponse;
use cyrano_domain::entities::{Message, Session};
use cyrano_domain::ports::{
    ListCheckpointChanges, ListCheckpointChangesInput, ListCheckpoints, ListCheckpointsInput,
};
use cyrano_domain::value_objects::CheckpointName;
use cyrano_shared::errors::DomainError;
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

/// What [`ListRewindFilesService`] needs.
pub struct ListRewindFilesServiceDeps {
    pub list_checkpoints: Arc<dyn ListCheckpoints>,
    pub list_changes: Arc<dyn ListCheckpointChanges>,
}

/// Which files a rewind takes back: those that changed while the agent worked on the prompts
/// that are dropped. What the user or another agent did to other files in the same folder stays.
pub struct ListRewindFilesService {
    deps: ListRewindFilesServiceDeps,
}

/// The agent's work on one prompt.
struct Turn {
    /// The files when it started.
    start: CheckpointName,
    /// The files when it was done; `None` when they could not be saved.
    end: Option<CheckpointName>,
}

#[cfg_attr(test, mockall::automock)]
impl ListRewindFilesService {
    pub fn new(deps: ListRewindFilesServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: ListRewindFilesServiceRequest<'a>,
    ) -> Result<ListRewindFilesServiceResponse, DomainError> {
        let ListRewindFilesServiceRequest {
            session,
            project,
            dropped,
        } = request;
        let dir = session.workdir(project);
        let turns = self.list_turns(session, dir, dropped).await?;
        let Some(first) = turns.first() else {
            return Ok(ListRewindFilesServiceResponse::default());
        };
        let mut by_agent = HashSet::new();
        let mut by_others = HashSet::new();
        for (index, turn) in turns.iter().enumerate() {
            let next = turns.get(index + 1).map(|next| &next.start);
            // Without its end, all that changed until the next one counts as the agent's.
            let end = turn.end.as_ref().or(next);
            by_agent.extend(self.changes(dir, &turn.start, end).await?);
            if let Some(end) = &turn.end {
                by_others.extend(self.changes(dir, end, next).await?);
            }
        }
        let changed: BTreeSet<_> = self.changes(dir, &first.start, None).await?.into_iter().collect();
        let restored: Vec<_> = changed
            .into_iter()
            .filter(|path| by_agent.contains(path))
            .collect();
        Ok(ListRewindFilesServiceResponse {
            checkpoint: Some(first.start.clone()),
            edited_by_others: restored
                .iter()
                .filter(|path| by_others.contains(*path))
                .cloned()
                .collect(),
            restored,
        })
    }
}

impl ListRewindFilesService {
    /// The agent's work on each of the prompts, in order. One stopped before it started has none.
    async fn list_turns(
        &self,
        session: &Session,
        dir: &str,
        messages: &[Message],
    ) -> Result<Vec<Turn>, DomainError> {
        let prefix = CheckpointName::session_prefix(session.id);
        let saved = self
            .deps
            .list_checkpoints
            .execute(ListCheckpointsInput { dir, prefix: &prefix })
            .await?;
        let is_saved = |name: &CheckpointName| saved.iter().any(|saved| saved == name.as_str());
        Ok(messages
            .iter()
            .filter(|message| message.is_prompt())
            .filter_map(|prompt| {
                let start = Some(CheckpointName::before_message(session.id, prompt.id)).filter(is_saved)?;
                let end = Some(CheckpointName::after_message(session.id, prompt.id)).filter(is_saved);
                Some(Turn { start, end })
            })
            .collect())
    }

    /// What changed from one checkpoint to another, or to now.
    async fn changes(
        &self,
        dir: &str,
        from: &CheckpointName,
        to: Option<&CheckpointName>,
    ) -> Result<Vec<String>, DomainError> {
        let input = ListCheckpointChangesInput {
            dir,
            from: from.as_str(),
            to: to.map(CheckpointName::as_str),
        };
        Ok(self.deps.list_changes.execute(input).await?)
    }
}

#[cfg(test)]
#[path = "list_rewind_files_service_tests.rs"]
mod tests;
