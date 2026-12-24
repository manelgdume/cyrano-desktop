use crate::request::ListProviderSpecsServiceRequest;
use crate::response::ListProviderSpecsServiceResponse;
use cyrano_domain::entities::{ProviderSpec, Settings};

/// Every provider the app knows: cloud ones, enabled local servers and custom endpoints.
#[derive(Debug, Default, Clone, Copy)]
pub struct ListProviderSpecsService;

#[cfg_attr(test, mockall::automock)]
impl ListProviderSpecsService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute<'a>(
        &self,
        request: ListProviderSpecsServiceRequest<'a>,
    ) -> ListProviderSpecsServiceResponse {
        let ListProviderSpecsServiceRequest { settings } = request;
        let mut specs = ProviderSpec::catalog();
        specs.extend(Self::local_server_specs(settings));
        specs.extend(Self::custom_endpoint_specs(settings));
        ListProviderSpecsServiceResponse { specs }
    }
}

impl ListProviderSpecsService {
    /// Enabled local servers (Ollama, LM Studio…), all OpenAI-compatible.
    fn local_server_specs(settings: &Settings) -> impl Iterator<Item = ProviderSpec> + '_ {
        settings
            .local_servers
            .iter()
            .filter(|server| server.enabled)
            .map(|server| ProviderSpec::local(&server.id, &server.label, &server.base_url))
    }

    /// Endpoints the user added; their key, if any, is in the keychain.
    fn custom_endpoint_specs(settings: &Settings) -> impl Iterator<Item = ProviderSpec> + '_ {
        settings
            .custom_endpoints
            .iter()
            .map(|endpoint| ProviderSpec::local(endpoint.provider_id(), &endpoint.name, &endpoint.base_url))
    }
}

#[cfg(test)]
#[path = "list_provider_specs_service_tests.rs"]
mod tests;
