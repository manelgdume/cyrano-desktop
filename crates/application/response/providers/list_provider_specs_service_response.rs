use cyrano_domain::entities::ProviderSpec;

/// What [`ListProviderSpecsService`](crate::services::ListProviderSpecsService) gives back.
pub struct ListProviderSpecsServiceResponse {
    pub specs: Vec<ProviderSpec>,
}
