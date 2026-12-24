use crate::entities::ModelPrice;

/// The prices that come with the app, for when newer ones cannot be downloaded.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait ListBundledPrices: Send + Sync {
    fn execute(&self) -> Vec<ModelPrice>;
}
