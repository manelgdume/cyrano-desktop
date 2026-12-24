use cyrano_domain::entities::TerminalId;

/// A terminal and the size to open its shell at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReopenTerminalUseCaseRequest {
    pub id: TerminalId,
    pub cols: u16,
    pub rows: u16,
}
