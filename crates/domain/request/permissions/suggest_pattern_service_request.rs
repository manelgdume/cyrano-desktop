use crate::value_objects::ToolKind;

#[derive(Debug, Clone, Copy)]
pub struct SuggestPatternServiceRequest<'a> {
    pub kind: ToolKind,
    pub subject: &'a str,
}
