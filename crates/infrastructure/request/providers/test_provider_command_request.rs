/// Input of [`test_provider_command`](crate::commands::providers::test_provider_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TestProviderCommandRequest {
    pub provider_id: String,
}
