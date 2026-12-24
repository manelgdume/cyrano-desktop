use cyrano_domain::entities::ProviderConfig;

/// What [`BuildProviderConfigService`](crate::services::BuildProviderConfigService) gives back.
pub struct BuildProviderConfigServiceResponse {
    pub config: ProviderConfig,
}
