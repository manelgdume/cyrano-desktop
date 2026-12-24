use cyrano_domain::entities::{AgentRun, PermissionRule, ToolCall};

/// What [`AuthorizeToolCallService`](crate::services::AuthorizeToolCallService) takes.
pub struct AuthorizeToolCallServiceRequest<'a> {
    /// Waits for permission while the user is asked.
    pub run: &'a mut AgentRun,
    /// Saved as awaiting permission while the user is asked.
    pub call: &'a mut ToolCall,
    /// The allowlist; "Always allow" adds to it for the rest of the message's calls.
    pub rules: &'a mut Vec<PermissionRule>,
}
