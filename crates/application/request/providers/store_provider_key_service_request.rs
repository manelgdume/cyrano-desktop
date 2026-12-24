#[derive(Debug, Clone, Copy)]
pub struct StoreProviderKeyServiceRequest<'a> {
    pub provider_id: &'a str,
    pub key: &'a str,
}
