use cyrano_domain::entities::TerminalId;

#[derive(Debug, Clone)]
pub struct WriteTerminalUseCaseRequest {
    pub id: TerminalId,
    pub data: String,
}
