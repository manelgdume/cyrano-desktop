/// What [`ReadProviderKeyService`](crate::services::ReadProviderKeyService) takes.
pub struct ReadProviderKeyServiceRequest<'a> {
    pub provider_id: &'a str,
}
