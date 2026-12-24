use cyrano_domain::entities::Message;
use cyrano_domain::entities::PermissionRequest;
use cyrano_domain::entities::ToolCall;

pub struct GetSessionHistoryUseCaseResponse {
    pub messages: Vec<Message>,
    pub tool_calls: Vec<ToolCall>,
    pub pending: Vec<PermissionRequest>,
}
