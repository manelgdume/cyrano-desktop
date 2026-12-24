/// Which tool calls a hook is for, and the one being made.
#[derive(Debug, Clone, Copy)]
pub struct MatchHookServiceRequest<'a> {
    /// Names, where `*` is any text; none for every tool.
    pub tools: &'a [String],
    /// What `target` must have, or all of it when it has a `*` (any text).
    pub pattern: Option<&'a str>,
    pub tool: &'a str,
    /// The command it runs or the path it works on.
    pub target: &'a str,
}
