#[derive(Debug, Clone, Copy)]
pub struct BuildUnifiedDiffServiceRequest<'a> {
    pub old: &'a str,
    pub new: &'a str,
    /// Shown in the `a/` and `b/` headers.
    pub path: &'a str,
}
