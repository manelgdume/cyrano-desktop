use cyrano_domain::entities::Settings;

/// What [`ListProviderSpecsService`](crate::services::ListProviderSpecsService) takes.
pub struct ListProviderSpecsServiceRequest<'a> {
    pub settings: &'a Settings,
}
