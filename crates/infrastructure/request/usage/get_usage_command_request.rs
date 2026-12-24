use crate::request::UsagePeriodRequest;

/// Input of [`get_usage_command`](crate::commands::usage::get_usage_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetUsageCommandRequest {
    pub period: UsagePeriodRequest,
}
