use cyrano_domain::entities::ModelPrice;

/// What [`FindModelPriceService`](crate::services::FindModelPriceService) returns.
#[derive(Debug, Clone, PartialEq)]
pub struct FindModelPriceServiceResponse {
    /// `None` when nobody lists it.
    pub price: Option<ModelPrice>,
}
