use crate::value_objects::{Cost, Usage};

/// One call a provider bills, as it reported it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BilledCall {
    /// The model that served it, in the provider's words, when it says.
    pub served_by: Option<String>,
    pub usage: Usage,
    /// Whether it was really served at the fast tier's price.
    pub fast: bool,
    /// What it cost, from the providers that say it.
    pub reported_cost: Option<Cost>,
}
