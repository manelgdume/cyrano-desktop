use cyrano_domain::value_objects::Effort;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum EffortRequest {
    Off,
    Minimal,
    Low,
    Medium,
    High,
    #[serde(rename = "xhigh")]
    XHigh,
    Max,
}

impl From<EffortRequest> for Effort {
    fn from(effort: EffortRequest) -> Self {
        match effort {
            EffortRequest::Off => Self::Off,
            EffortRequest::Minimal => Self::Minimal,
            EffortRequest::Low => Self::Low,
            EffortRequest::Medium => Self::Medium,
            EffortRequest::High => Self::High,
            EffortRequest::XHigh => Self::XHigh,
            EffortRequest::Max => Self::Max,
        }
    }
}
