use cyrano_domain::entities::SessionOverview;

/// What [`ListSessionOverviewsService`](crate::services::ListSessionOverviewsService) gives back.
pub struct ListSessionOverviewsServiceResponse {
    pub sessions: Vec<SessionOverview>,
}
