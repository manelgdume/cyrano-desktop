/// What [`ReadProjectInstructionsService`](crate::services::ReadProjectInstructionsService) takes.
pub struct ReadProjectInstructionsServiceRequest<'a> {
    /// Directory the agent works in.
    pub workdir: &'a str,
}
