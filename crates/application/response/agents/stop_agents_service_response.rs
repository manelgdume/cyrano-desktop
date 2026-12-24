/// What [`StopAgentsService`](crate::services::StopAgentsService) gives back.
pub struct StopAgentsServiceResponse {
    /// How many agents were working or queued.
    pub stopped: usize,
}
