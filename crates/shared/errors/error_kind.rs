/// What kind of failure an error is, whatever domain it comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    /// The input breaks a rule (empty name, bad id…).
    InvalidInput,
    /// Something that was asked for does not exist.
    NotFound,
    /// The request conflicts with the current state (a run already active…).
    Conflict,
    /// Something outside the app failed: storage, network, a CLI, the keychain…
    Unavailable,
    /// The user stopped it.
    Cancelled,
}
