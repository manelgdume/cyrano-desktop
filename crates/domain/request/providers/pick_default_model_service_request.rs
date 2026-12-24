use crate::entities::ModelInfo;
use crate::value_objects::ModelRef;

#[derive(Debug, Clone, Copy)]
pub struct PickDefaultModelServiceRequest<'a> {
    pub configured: Option<&'a ModelRef>,
    pub available: &'a [ModelInfo],
}
