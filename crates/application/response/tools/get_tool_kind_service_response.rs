use cyrano_domain::value_objects::ToolKind;

/// What [`GetToolKindService`](crate::services::GetToolKindService) gives back.
pub struct GetToolKindServiceResponse {
    pub kind: ToolKind,
}
