use crate::entities::{Project, ProjectId, SessionId};
use crate::value_objects::{AgentMode, AgentRole, Effort, ModelRef};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// A conversation with an agent, inside a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    /// A subagent has the id of the tool call that started it.
    pub id: SessionId,
    pub project_id: ProjectId,
    /// The session whose agent started this one, a subagent. The user sees it inside its parent,
    /// never as a session of its own, and it works in its parent's files.
    pub parent_id: Option<SessionId>,
    pub title: String,
    /// Git branch the agent works on (`agent/<slug>`).
    pub branch: Option<String>,
    /// Branch the worktree starts from, picked when the session is created; `None` starts it
    /// from the project's checked-out branch.
    pub base_branch: Option<String>,
    /// Worktree the agent works in.
    pub worktree_path: Option<String>,
    /// Ask, agent or plan, picked in the composer.
    pub agent_mode: AgentMode,
    /// Model picked in the composer; `None` uses the default model from settings.
    pub model: Option<ModelRef>,
    /// Reasoning level picked in the composer; `None` uses the default from settings.
    pub effort: Option<Effort>,
    /// Fast mode, on models that take it.
    pub fast: bool,
    /// Input tokens at which the provider compacts older context; `None` keeps the whole
    /// conversation up to the model's window.
    pub compact_at: Option<u64>,
    pub archived: bool,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

impl Session {
    pub const DEFAULT_TITLE: &'static str = "New agent";
    /// What the branches made for agents start with.
    pub const AGENT_BRANCH_PREFIX: &'static str = "agent/";

    /// One that has not started, with the default title and settings.
    pub fn new(id: SessionId, project_id: ProjectId, created_at: OffsetDateTime) -> Self {
        Self {
            id,
            project_id,
            parent_id: None,
            title: Self::DEFAULT_TITLE.into(),
            branch: None,
            base_branch: None,
            worktree_path: None,
            agent_mode: AgentMode::default(),
            model: None,
            effort: None,
            fast: false,
            compact_at: None,
            archived: false,
            created_at,
            updated_at: created_at,
        }
    }

    pub fn role(&self) -> AgentRole {
        match self.parent_id {
            Some(_) => AgentRole::Subagent,
            None => AgentRole::Main,
        }
    }

    /// The session the user sees: the parent of a subagent, or else itself. Its plugins are the
    /// ones used, and it is where permission is asked.
    pub fn visible_id(&self) -> SessionId {
        self.parent_id.unwrap_or(self.id)
    }

    /// Not named by the user nor after a task yet.
    pub fn has_default_title(&self) -> bool {
        self.title == Self::DEFAULT_TITLE
    }

    /// The branch it works on, when it was made for an agent and is not one of the user's.
    pub fn agent_branch(&self) -> Option<&str> {
        self.branch
            .as_deref()
            .filter(|branch| branch.starts_with(Self::AGENT_BRANCH_PREFIX))
    }

    /// Where the session works: its worktree, or else the project root.
    pub fn workdir<'a>(&'a self, project: &'a Project) -> &'a str {
        self.worktree_path.as_deref().unwrap_or(&project.root_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn session(worktree_path: Option<&str>) -> Session {
        Session {
            worktree_path: worktree_path.map(String::from),
            ..Session::new(
                SessionId(Uuid::nil()),
                ProjectId(Uuid::nil()),
                OffsetDateTime::UNIX_EPOCH,
            )
        }
    }

    #[test]
    fn only_a_branch_made_for_an_agent_is_its_own() {
        let on = |branch: &str| Session {
            branch: Some(branch.into()),
            ..session(None)
        };

        assert_eq!(on("agent/fix-login").agent_branch(), Some("agent/fix-login"));
        assert_eq!(on("main").agent_branch(), None);
        assert_eq!(session(None).agent_branch(), None);
    }

    #[test]
    fn a_subagent_is_seen_in_its_parent() {
        let parent = SessionId(Uuid::from_u128(7));
        let subagent = Session {
            parent_id: Some(parent),
            ..session(None)
        };

        assert_eq!(
            (subagent.role(), subagent.visible_id()),
            (AgentRole::Subagent, parent)
        );
        let main = session(None);
        assert_eq!((main.role(), main.visible_id()), (AgentRole::Main, main.id));
    }

    #[test]
    fn works_in_its_worktree_or_else_in_the_project_root() {
        let project = Project::new(
            ProjectId(Uuid::nil()),
            "api",
            "/code/api",
            OffsetDateTime::UNIX_EPOCH,
        )
        .unwrap();

        assert_eq!(session(Some("/wt/api-1")).workdir(&project), "/wt/api-1");
        assert_eq!(session(None).workdir(&project), "/code/api");
    }
}
