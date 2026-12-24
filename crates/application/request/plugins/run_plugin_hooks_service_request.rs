use crate::request::HookToolCall;
use cyrano_domain::entities::Session;
use cyrano_domain::value_objects::HookEvent;

/// What happened, and where.
pub struct RunPluginHooksServiceRequest<'a> {
    pub event: HookEvent,
    pub session: &'a Session,
    /// The session's worktree, or the project root.
    pub root: &'a str,
    /// For the events about one.
    pub tool: Option<HookToolCall<'a>>,
    /// What else the hooks find in their environment.
    pub env: Vec<(String, String)>,
}
