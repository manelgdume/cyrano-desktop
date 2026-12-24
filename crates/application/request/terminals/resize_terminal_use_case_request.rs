use cyrano_domain::entities::TerminalId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResizeTerminalUseCaseRequest {
    pub id: TerminalId,
    pub cols: u16,
    pub rows: u16,
}
