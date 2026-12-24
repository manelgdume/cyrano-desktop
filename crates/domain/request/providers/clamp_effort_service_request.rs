use crate::value_objects::Effort;

#[derive(Debug, Clone, Copy)]
pub struct ClampEffortServiceRequest<'a> {
    pub wanted: Effort,
    /// Levels the model accepts, lowest first; empty when it has no reasoning control.
    pub supported: &'a [Effort],
}
