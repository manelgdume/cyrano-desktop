use cyrano_domain::entities::ProviderConfig;

/// What [`ResolveProviderConfigService`](crate::services::ResolveProviderConfigService) gives back.
pub struct ResolveProviderConfigServiceResponse {
    pub config: ProviderConfig,
}
