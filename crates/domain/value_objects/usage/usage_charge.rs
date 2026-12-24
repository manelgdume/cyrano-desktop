use crate::value_objects::Cost;

/// What a call to a model cost, as far as the app can tell. What it cannot tell is never a zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageCharge {
    /// What the provider said, or its price by the tokens.
    Priced(Cost),
    /// It ran on a local server.
    Free,
    /// The tokens are known, but not what the model costs.
    Unpriced,
    /// The reply was cut before the provider said what it used.
    Unmeasured,
}

impl UsageCharge {
    /// Text it is stored as; the cost of a priced one goes apart.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Priced(_) => "priced",
            Self::Free => "free",
            Self::Unpriced => "unpriced",
            Self::Unmeasured => "unmeasured",
        }
    }

    pub fn cost(self) -> Option<Cost> {
        match self {
            Self::Priced(cost) => Some(cost),
            Self::Free | Self::Unpriced | Self::Unmeasured => None,
        }
    }
}
