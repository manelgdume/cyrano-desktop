/// A hook plugin's command, where and for how long it runs, and what it finds in its environment.
pub struct RunHookCommandServiceRequest<'a> {
    pub command: &'a str,
    pub folder: &'a str,
    pub timeout_ms: u64,
    pub env: &'a [(String, String)],
}
