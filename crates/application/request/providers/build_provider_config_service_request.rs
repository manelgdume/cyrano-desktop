use cyrano_domain::entities::ProviderSpec;

/// What [`BuildProviderConfigService`](crate::services::BuildProviderConfigService) takes.
pub struct BuildProviderConfigServiceRequest<'a> {
    pub spec: &'a ProviderSpec,
}
