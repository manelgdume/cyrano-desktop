use super::*;
use cyrano_domain::entities::{CustomEndpoint, CustomEndpointId};
use uuid::Uuid;

fn list(settings: &Settings) -> Vec<ProviderSpec> {
    ListProviderSpecsService::new()
        .execute(ListProviderSpecsServiceRequest { settings })
        .specs
}

fn without_local_servers() -> Settings {
    Settings {
        local_servers: Vec::new(),
        ..Settings::default()
    }
}

#[test]
fn the_cloud_providers_are_always_there() {
    let specs = list(&without_local_servers());

    assert_eq!(specs, ProviderSpec::catalog());
}

#[test]
fn local_servers_count_while_enabled() {
    let mut settings = Settings::default();
    settings.local_servers[0].enabled = false;

    let specs = list(&settings);

    let lmstudio = ProviderSpec::local("lmstudio", "LM Studio", "http://localhost:1234/v1");
    assert_eq!(specs[ProviderSpec::catalog().len()..], [lmstudio]);
}

#[test]
fn the_endpoints_of_the_user_are_local_providers() {
    let endpoint = CustomEndpoint {
        id: CustomEndpointId(Uuid::from_u128(1)),
        name: "vLLM".into(),
        base_url: "http://gpu:8000/v1".into(),
    };
    let settings = Settings {
        custom_endpoints: vec![endpoint.clone()],
        ..without_local_servers()
    };

    let specs = list(&settings);

    let expected = ProviderSpec::local(endpoint.provider_id(), "vLLM", "http://gpu:8000/v1");
    assert_eq!(specs[ProviderSpec::catalog().len()..], [expected]);
}
