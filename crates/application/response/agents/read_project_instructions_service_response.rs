use cyrano_domain::entities::InstructionsFile;

/// What [`ReadProjectInstructionsService`](crate::services::ReadProjectInstructionsService) returns.
#[derive(Debug)]
pub struct ReadProjectInstructionsServiceResponse {
    pub files: Vec<InstructionsFile>,
}
