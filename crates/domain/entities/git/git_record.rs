use time::OffsetDateTime;

/// A git command the app ran, for the git output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitRecord {
    pub time: OffsetDateTime,
    /// The folder it ran in.
    pub dir: String,
    /// As it would be typed, without passwords.
    pub command: String,
    pub ok: bool,
    pub duration_ms: u64,
    /// What git said; empty when it had nothing to say.
    pub output: String,
}
