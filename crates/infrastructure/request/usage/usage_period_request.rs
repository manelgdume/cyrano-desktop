use cyrano_domain::value_objects::UsagePeriod;

/// The last 7 days, the last 30 or everything.
#[derive(Debug, Clone, Copy, serde::Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum UsagePeriodRequest {
    Week,
    Month,
    All,
}

impl From<UsagePeriodRequest> for UsagePeriod {
    fn from(period: UsagePeriodRequest) -> Self {
        match period {
            UsagePeriodRequest::Week => Self::Week,
            UsagePeriodRequest::Month => Self::Month,
            UsagePeriodRequest::All => Self::All,
        }
    }
}
