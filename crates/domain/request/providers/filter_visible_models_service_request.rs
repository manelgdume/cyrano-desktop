use crate::entities::ModelInfo;

#[derive(Debug, Clone, Copy)]
pub struct FilterVisibleModelsServiceRequest<'a> {
    pub models: &'a [ModelInfo],
    /// `provider/model` keys the user hid.
    pub hidden: &'a [String],
}
